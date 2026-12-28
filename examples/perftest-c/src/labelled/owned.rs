use super::*;
use crate::conversion_allocations::check_cost;
use perftest_flat::LabelledPayload;
use std::mem::MaybeUninit;

fn row(id: i64) -> LabelledPayload {
    LabelledPayload {
        id,
        seq: -1,
        value: 0.5,
        flag: true,
        label: match id % 3 {
            0 => Some(Box::new("abc".into())),
            1 => Some(Box::default()),
            _ => None,
        },
    }
}

#[test]
fn null_label_has_no_other_owner() {
    // Keep this exhaustive even after regenerating the bindings. Revisit
    // retire_labelled_row in the C client if the record gains another field.
    let LabelledPayload {
        id,
        seq,
        value,
        flag,
        label,
    } = row(2);
    let _: (i64, i32, f64, bool) = (id, seq, value, flag);
    assert!(label.is_none());
}

#[test]
fn take_preserves_each_box_and_releases_the_previous_row() {
    unsafe {
        let storage = labelled_storage_new();
        let mut previous = 0;
        for id in 0..6 {
            let input = row(id);
            let label = input.label.as_deref().map(std::ptr::from_ref);
            let mut slot = MaybeUninit::uninit();
            check_cost(0, 0, || {
                let owner = __PbRecord_payload::from_rust(input).unwrap();
                slot.write(owner.0);
                std::mem::forget(owner);
            });
            let mut slot = slot.assume_init();
            assert_eq!(slot.label.cast_const(), label.unwrap_or(std::ptr::null()));
            // Only the replacement vector allocates. The old vector and its label die here.
            check_cost(1, previous, || {
                labelled_storage_put_by_take(storage, &mut slot)
            });
            assert!(slot.label.is_null());
            check_cost(0, 0, || labelled_drop_payload(&mut slot));
            let [stored] = (*storage).as_slice() else {
                panic!("expected replacement")
            };
            assert_eq!(stored.id, id);
            assert_eq!(stored.label.as_deref().map(std::ptr::from_ref), label);
            previous = 1 + [2, 1, 0][id as usize % 3];
        }
        check_cost(0, previous + 1, || labelled_drop_storage(storage));
    }
}

#[test]
fn borrowed_writes_clone_the_label_before_updating_the_caller() {
    unsafe {
        let storage = labelled_storage_new();
        *storage = (0..3).map(row).collect();
        let owner = __PbRecord_payload::from_rust(row(0)).unwrap();
        let mut slot = owner.0;
        std::mem::forget(owner);
        let label = slot.label;

        // Replace three rows, including a nonempty string and an empty box.
        check_cost(3, 4, || labelled_storage_put_by_read(storage, &slot));
        assert_eq!((slot.label, slot.seq), (label, -1));
        (*slot.label).push('!');
        let [stored] = (*storage).as_slice() else {
            panic!("expected one stored clone")
        };
        assert_eq!(stored.label.as_deref().unwrap(), "abc");

        slot.seq = 73;
        check_cost(3, 3, || {
            labelled_storage_put_by_read_and_update(storage, &mut slot)
        });
        assert_eq!((slot.label, slot.seq), (label, 74));
        check_cost(0, 2, || labelled_drop_payload(&mut slot));
        let [stored] = (*storage).as_slice() else {
            panic!("expected one stored clone")
        };
        assert_eq!(stored.seq, 73);
        assert_eq!(stored.label.as_deref().unwrap(), "abc!");
        check_cost(0, 4, || labelled_drop_storage(storage));
    }
}

#[test]
fn clones_and_typed_cleanup_pay_only_for_source_owners() {
    unsafe {
        let storage = labelled_storage_new();
        let mut single = MaybeUninit::uninit();
        let mut batch = MaybeUninit::uninit();
        check_cost(0, 0, || {
            assert_eq!(labelled_storage_get(storage, single.as_mut_ptr()), 0);
            assert_eq!(labelled_storage_get_vec(storage, batch.as_mut_ptr()), 0);
        });
        *storage = (0..16).map(row).collect();
        // Six nonempty labels (box + bytes), five empty boxes and one row block.
        let batch_cost = 6 * 2 + 5 + 1;
        check_cost(2, 0, || {
            assert_eq!(labelled_storage_get(storage, single.as_mut_ptr()), 1);
        });
        check_cost(batch_cost, 0, || {
            assert_eq!(labelled_storage_get_vec(storage, batch.as_mut_ptr()), 1);
        });
        let mut single = single.assume_init();
        let mut batch = batch.assume_init();
        check_cost(0, batch_cost + 1, || labelled_drop_storage(storage));
        check_cost(0, 2, || labelled_drop_payload(&mut single));
        check_cost(0, batch_cost, || labelled_drop_batch(&mut batch));
        check_cost(0, 0, || {
            labelled_drop_payload(&mut single);
            labelled_drop_batch(&mut batch);
        });
    }
}

#[test]
fn late_failure_rolls_back_both_pending_outputs() {
    // The exported getters are infallible. Inject an error after their generated
    // guards acquire the clones but before either ownership commit.
    let storage: Vec<_> = (0..16).map(row).collect();
    let single = perftest_flat::labelled_storage_get(&storage).unwrap();
    let rows = perftest_flat::labelled_storage_get_vec(&storage).unwrap();
    let block = rows.as_ptr();
    let boxes: [_; 16] = std::array::from_fn(|i| rows[i].label.as_deref().map(std::ptr::from_ref));
    let prepare = || -> Result<(), ()> {
        let _one = __PbRecord_payload::from_rust(single).unwrap();
        let batch = __PbOwned_batch::guard(rows);
        let view = unsafe { labelled_batch_view(&batch.0) };
        assert_eq!(view.data.cast::<LabelledPayload>(), block);
        assert_eq!(view.len, boxes.len());
        for (i, label) in boxes.iter().enumerate() {
            assert_eq!(
                unsafe { (*view.data.add(i)).label.cast_const() },
                label.unwrap_or(std::ptr::null())
            );
        }
        Err(())
    };
    check_cost(0, 2 + 18, || assert!(prepare().is_err()));
    assert_eq!(storage[0].label.as_deref().unwrap().as_str(), "abc");
}
