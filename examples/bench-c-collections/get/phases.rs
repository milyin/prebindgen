// Diagnostic only. Link against the fixture's release flat crate. Hold groups
// of results live so each stage can be timed and counted independently.
use perftest_flat as flat;
use std::{hint::black_box, time::Instant};

#[cfg(count)]
unsafe extern "C" {
    fn start();
    fn stop(counts: *mut u64);
}

#[derive(Default, Clone, Copy)]
struct Sample {
    ns: u128,
    counts: [u64; 4],
}
impl Sample {
    fn measure(&mut self, f: impl FnOnce()) {
        #[cfg(count)]
        unsafe {
            start()
        };
        let begin = Instant::now();
        f();
        self.ns += begin.elapsed().as_nanos();
        #[cfg(count)]
        unsafe {
            let mut delta = [0; 4];
            stop(delta.as_mut_ptr());
            for (total, change) in self.counts.iter_mut().zip(delta) {
                *total += change;
            }
        }
    }
}

#[repr(C)]
struct Row {
    id: i64,
    seq: i32,
    value: f64,
    flag: u8,
    label: *mut String,
}

const GROUP: usize = 64;
const REPS: usize = if cfg!(count) { 16 } else { 2048 };

fn probe(n: usize, labelled: bool, round: usize) {
    let input: Vec<_> = (0..n)
        .map(|i| {
            flat::take(
                i as i64 + 7,
                -3 - i as i32,
                i as f64 + 0.25,
                i % 2 == 0,
                labelled.then(|| format!("hello, row {i:02}")),
            )
        })
        .collect();
    let mut storage = flat::storage_new();
    flat::storage_put_slice(&mut storage, &input);
    let mut batches = Vec::with_capacity(GROUP);
    let mut values = Vec::with_capacity(GROUP * n);
    let mut fields = Vec::with_capacity(GROUP * n);
    let mut rows = Vec::with_capacity(GROUP * n);
    let mut samples = [Sample::default(); 5];
    for _ in 0..REPS {
        samples[0].measure(|| {
            for _ in 0..GROUP {
                if n == 1 {
                    values.push(flat::storage_get(black_box(&storage)).unwrap());
                } else {
                    batches.push(flat::storage_get_vec(black_box(&storage)).unwrap());
                }
            }
        });
        samples[1].measure(|| {
            for batch in batches.drain(..) {
                values.extend(batch);
            }
            black_box(&values);
        });
        samples[2].measure(|| {
            for v in values.drain(..) {
                fields.push(flat::unpack(v));
            }
            black_box(&fields);
        });
        samples[3].measure(|| {
            for v in fields.drain(..) {
                rows.push(Row {
                    id: v.id,
                    seq: v.seq,
                    value: v.value,
                    flag: v.flag.into(),
                    label: v
                        .label
                        .map_or(std::ptr::null_mut(), |s| Box::into_raw(Box::new(s))),
                });
            }
            black_box(&rows);
        });
        samples[4].measure(|| {
            for row in rows.drain(..) {
                if !row.label.is_null() {
                    // This is the unique owner created in the preceding stage.
                    unsafe { drop(Box::from_raw(row.label)) };
                }
            }
        });
    }
    for (phase, s) in ["clone", "flatten", "unpack", "transfer", "release"]
        .into_iter()
        .zip(samples)
    {
        let calls = (GROUP * REPS) as u64;
        let [a, r, bytes, free] = s.counts.map(|x| {
            assert_eq!(x % calls, 0);
            x / calls
        });
        println!(
            "{round},{n},{labelled},{phase},{calls},{},{a},{r},{bytes},{free}",
            s.ns
        );
    }
}

fn main() {
    println!("round,n,label,phase,calls,ns,alloc,realloc,bytes,free");
    for r in 0..if cfg!(count) { 2 } else { 16 } {
        for j in 0..4 {
            let k = (j + r) % 4;
            probe(if k < 2 { 1 } else { 16 }, k % 2 == 1, r);
        }
    }
}
