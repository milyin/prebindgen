//! Migrated from main; unsupported declarations remain commented in place.
use prebindgen_c::prelude::*;
use prebindgen_c::{expand_param, expand_return, fields, fun, COutputConfig};
use prebindgen_c::{CInputLeafOp, CInputUnary, COutputBranch, COutputLeafOp, COutputUnary};
use prebindgen_declarations::{convert, from, into, try_from, try_into, SequenceDelivery};
use syn::parse_quote as pq;

fn main() {
    // The C / cbindgen adapter. Name-mangling rules turn each Rust type/function
    // into its C name (e.g. `Payload` -> `payload_t`, `String` -> `string_t`).
    let mut cbindgen = prebindgen_c::Cbindgen::builder()
        .constant("DURATION_MAX_MILLIS")
        .convert(
            convert!(WireMarker)
                .input(fun!(wire_marker_new))
                .output(fun!(wire_marker_value)),
        )
        .tagged_union("wire_checked_event", pq!(WireCheckedEvent))
        .function(fun!(wire_checked_new))
        .function(fun!(wire_checked_callback))
        .function(
            fun!(wire_bare_echo)
                .expand_param("value", prebindgen_c::CInputConfig::enum_fields([]))
                .expand_return(COutputConfig::enum_fields([])),
        )
        .panic()
        .tagged_union("wire_optional_event", pq!(WireOptionalEvent))
        .function(fun!(wire_optional_echo))
        .panic()
        .function(fun!(wire_optional_none))
        .panic()
        .tagged_union("wire_event", pq!(WireEvent))
        .tagged_union("wire_empty", pq!(WireEmpty))
        .function(fun!(wire_empty_echo))
        .panic()
        .tagged_union("wire_owned_event", pq!(WireOwnedEvent))
        .function(fun!(wire_owned_new))
        .panic()
        .function(fun!(wire_owned_echo))
        .panic()
        .function(fun!(wire_owned_callback))
        .panic()
        .function(fun!(wire_owned_rows).expand_return(COutputConfig::Unary {
            operation: COutputUnary::Sequence {
                delivery: SequenceDelivery::Value,
                mode: None,
            },
            child: Box::new(COutputConfig::value()),
        }))
        .panic()
        .function(
            fun!(wire_owned_rows_new).expand_return(COutputConfig::Unary {
                operation: COutputUnary::Sequence {
                    delivery: SequenceDelivery::Value,
                    mode: None,
                },
                child: Box::new(COutputConfig::value()),
            }),
        )
        .panic()
        .tagged_union("wire_decision", pq!(Result<i64,String>))
        .tagged_union("wire_notice", pq!(Result<(),String>))
        .function(fun!(wire_event_echo))
        .panic()
        .function(fun!(wire_event_callback))
        .panic()
        .function(fun!(wire_result_echo).result_as_value())
        .panic()
        .function(fun!(wire_result_callback).result_as_value())
        .panic()
        .convert(
            convert!(Millis)
                .input(fun!(millis_from_long))
                .output(fun!(millis_value)),
        )
        .function(fun!(millis_add))
        .panic()
        .function(
            fun!(millis_accumulate)
                .expand_param(
                    "pair",
                    expand_param!(MillisPair).variant_fields(prebindgen_c::param_fields!()),
                )
                .expand_return(expand_return!(MillisPair).fields(fields!())),
        )
        .panic()
        .convert(
            convert!(CanonMillis)
                .input(fun!(canonical_millis_new))
                .output(fun!(canonical_millis_value)),
        )
        .convert(convert!(CanonCelsius).input(from!(i32)).output(into!(i32)))
        .convert(
            convert!(CanonPercent)
                .input(try_from!(i32))
                .output(try_into!(i32)),
        )
        .convert(
            convert!(CanonOwned)
                .input(fun!(canonical_owned_new))
                .output(fun!(canonical_owned_token)),
        )
        .opaque_ptr("canonical_token", syn::parse_quote!(CanonToken))
        .error("canonical_error", syn::parse_quote!(CanonError))
        .function(
            fun!(canonical_millis_borrow)
                .expand_param("value", expand_param!(&CanonMillis).reconstruct()),
        )
        .panic()
        .function(fun!(canonical_millis_from_token).expand_param(
            "value",
            convert!(CanonMillis).input(fun!(canonical_from_borrowed_token)),
        ))
        .panic()
        .function(fun!(canonical_millis_echo))
        .panic()
        .function(
            fun!(canonical_millis_echo)
                .name("canonical_millis_echo_i32")
                .expand_param("value", convert!(CanonMillis).input(from!(i32)))
                .expand_return(convert!(CanonMillis).output(into!(i32))),
        )
        .panic()
        .function(
            fun!(canonical_millis_echo)
                .name("seconds_to_micros")
                .expand_param(
                    "value",
                    convert!(CanonMillis).input(fun!(millis_from_seconds)),
                )
                .expand_return(convert!(CanonMillis).output(fun!(millis_to_micros))),
        )
        .panic()
        .function(fun!(canonical_millis_optional))
        .panic()
        .function(fun!(canonical_millis_boxed))
        .panic()
        .function(
            fun!(canonical_millis_rows).expand_return(COutputConfig::Unary {
                operation: COutputUnary::Sequence {
                    delivery: SequenceDelivery::Value,
                    mode: None,
                },
                child: Box::new(COutputConfig::value()),
            }),
        )
        .panic()
        .function(fun!(canonical_millis_callback))
        .panic()
        .function(fun!(canonical_millis_notify))
        .panic()
        .function(fun!(canonical_millis_static))
        .panic()
        .function(fun!(canonical_celsius))
        .panic()
        .function(
            fun!(canonical_millis_local)
                .expand_param("value", convert!(CanonMillis).input(from!(i32)))
                .expand_return(convert!(CanonMillis).output(into!(i32))),
        )
        .panic()
        .function(fun!(canonical_domain_error))
        .function(fun!(canonical_token_new))
        .panic()
        .function(fun!(canonical_token_value))
        .panic()
        .function(fun!(canonical_live))
        .panic()
        .function(fun!(canonical_consume))
        .function(fun!(canonical_owned_callback))
        .panic()
        // These coverage fixtures intentionally construct temporary owned buffers
        // for borrowed String/Vec parameters; ordinary shared inputs never do so.
        .expand(expand_param!(&String).reconstruct())
        .expand(expand_param!(&Vec<u8>).reconstruct())
        .expand(expand_param!(&Vec<i64>).reconstruct())
        .function(
            fun!(shared_input_move)
                .expand_param("value", expand_param!(&OwnedResource).reconstruct()),
        )
        .function(fun!(shared_input_checked))
        .function(fun!(shared_input_echo))
        .panic()
        .function(fun!(shared_input_fixed))
        .function(fun!(shared_input_optional))
        .panic()
        .function(
            fun!(shared_input_copy).expand_param("values", expand_param!(&[i64]).reconstruct()),
        )
        .panic()
        .function(fun!(shared_input_vector))
        .panic()
        .function(fun!(shared_input_optional_vector))
        .panic()
        .function(fun!(shared_input_string))
        .panic()
        .function(fun!(shared_input_bytes))
        .panic()
        .function(fun!(shared_input_text))
        .panic()
        .function(fun!(shared_input_qualified_bytes))
        .panic()
        .function(fun!(shared_input_rows).expand_param(
            "rows",
            expand_param!(SharedInputRow).variant(fun!(shared_input_row_new)),
        ))
        .panic()
        .opaque_ptr("numeric_loan_owner", pq!(NumericLoanOwner))
        .function(fun!(numeric_loan_new))
        .panic()
        .function(fun!(numeric_loan_values))
        .panic()
        .function(fun!(numeric_loan_fixed))
        .panic()
        .function(fun!(numeric_loan_optional))
        .panic()
        .function(fun!(numeric_loan_checked))
        .function(fun!(numeric_loan_slice_mut))
        .panic()
        .function(fun!(numeric_loan_fixed_mut))
        .panic()
        .function(fun!(numeric_loan_bytes_mut))
        .panic()
        .function(fun!(numeric_loan_checked_mut))
        .function(fun!(numeric_loan_address))
        .panic()
        .function(fun!(numeric_loan_capacity))
        .panic()
        .function(fun!(numeric_loan_copy).expand_return(expand_return!(&[i64]).field_self_cloned()))
        .panic()
        .function(
            fun!(numeric_loan_owned).expand_return(
                expand_return!(NumericLoanOwner)
                    .field_self_into()
                    .field(fun!(numeric_loan_values)),
            ),
        )
        .panic()
        .function(
            fun!(numeric_loan_vector).expand_return(expand_return!(Vec<i64>).field_self_into()),
        )
        .function(fun!(numeric_loan_emit))
        .panic()
        .function(fun!(numeric_loan_static_bytes))
        .function(fun!(numeric_loan_static_text))
        .opaque_ptr("mutable_bytes", pq!(MutableBytes))
        .function(fun!(mutable_bytes_new))
        .panic()
        .function(fun!(mutable_bytes_mut))
        .panic()
        .function(fun!(mutable_bytes_boxed))
        .panic()
        .function(fun!(mutable_bytes_optional))
        .panic()
        .function(fun!(mutable_bytes_nested))
        .panic()
        .function(fun!(mutable_bytes_result))
        .function(fun!(mutable_bytes_result_optional))
        .function(fun!(mutable_bytes_address))
        .panic()
        .function(fun!(mutable_bytes_value))
        .panic()
        .function(fun!(mutable_bytes_capacity))
        .panic()
        .function(fun!(mutable_bytes_drops))
        .panic()
        .function(fun!(mutable_bytes_vector))
        .opaque_ptr("borrow_packet", pq!(BorrowPacket))
        .opaque_ptr("borrow_no_clone", pq!(BorrowNoClone))
        .function(fun!(borrow_packet_new))
        .panic()
        .function(fun!(borrow_packet_len))
        .panic()
        .function(fun!(borrow_packet_ref))
        .panic()
        .function(fun!(borrow_packet_optional))
        .panic()
        .function(fun!(borrow_packet_emit))
        .panic()
        .function(
            fun!(borrow_packet_emit_copy).expand_param(
                "callback",
                prebindgen_c::callback!(impl Fn(&BorrowPacket))
                    .expand_param(0, expand_return!(BorrowPacket).field_self_cloned()),
            ),
        )
        .panic()
        .function(fun!(borrow_packet_emit_expanded).expand_param(
            "callback",
            prebindgen_c::callback!(impl Fn(&BorrowPacket)).expand_param(
                0,
                expand_return!(BorrowPacket).field(fun!(borrow_packet_len)),
            ),
        ))
        .panic()
        .function(fun!(borrow_packet_emit_expanded_other).expand_param(
            "callback",
            prebindgen_c::callback!(impl Fn(&BorrowPacket)).expand_param(
                0,
                expand_return!(BorrowPacket).field(fun!(borrow_packet_len_plus_one)),
            ),
        ))
        .panic()
        .function(fun!(borrow_packet_emit_optional))
        .panic()
        .function(fun!(borrow_packet_emit_worker))
        .panic()
        .function(fun!(borrow_packet_counter))
        .panic()
        .function(fun!(borrow_no_clone_new))
        .panic()
        .function(fun!(borrow_no_clone_value))
        .panic()
        .function(fun!(borrow_no_clone_emit))
        .panic()
        .function(fun!(borrow_no_clone_add))
        .panic()
        .function(fun!(borrow_no_clone_emit_mut))
        .opaque_ptr("c_output_resource", pq!(CallbackRowResource))
        .expand(
            expand_return!(CallbackRow)
                .field(fun!(c_output_first))
                .field(fun!(c_output_label))
                .field(fun!(c_output_second)),
        )
        .function(fun!(c_output_rows).output(c_output_rows()))
        .function(fun!(c_output_nested).output(c_output_nested_rows()))
        .function(
            fun!(c_output_pair).output(prebindgen_c::COutputConfig::Branch {
                operation: COutputBranch::OwnedFields,
                children: vec![c_output_rows(), c_output_rows()],
            }),
        )
        .output(prebindgen_c::COutputConfig::for_type(
            pq!(Vec<CallbackRow>),
            c_output_rows(),
        ))
        .output(prebindgen_c::COutputConfig::for_type(
            pq!(Vec<Vec<CallbackRow>>),
            c_output_nested_rows(),
        ))
        .function(fun!(c_output_callback))
        .panic()
        .function(fun!(callback_row_resource_live))
        .panic()
        .function(fun!(callback_row_resource_id))
        .panic()
        .function(fun!(collection_input_plain))
        .panic()
        .function(fun!(collection_input_custom).expand_param(
            "values",
            expand_param!(i64).variant(fun!(collection_input_value)),
        ))
        .panic()
        .function(fun!(collection_input_slice))
        .panic()
        .function(fun!(collection_input_array))
        .panic()
        .function(fun!(collection_input_optional_array))
        .panic()
        .function(fun!(collection_input_optional))
        .panic()
        .function(
            fun!(buffer_views_text).expand_return(
                expand_return!(String)
                    .field_self()
                    .field(fun!(buffer_views_text_len)),
            ),
        )
        .panic()
        .function(
            fun!(buffer_views_bytes).expand_return(
                expand_return!(Vec<u8>)
                    .field_self()
                    .field(fun!(buffer_views_bytes_len)),
            ),
        )
        .panic()
        .function(
            fun!(buffer_views_optional_text).expand_return(
                expand_return!(Option<String>)
                    .field_self()
                    .field(fun!(buffer_views_optional_text_len)),
            ),
        )
        .panic()
        .function(
            fun!(buffer_views_optional_bytes).expand_return(
                expand_return!(Option<Vec<u8>>)
                    .field_self()
                    .field(fun!(buffer_views_optional_bytes_len)),
            ),
        )
        .panic()
        .function(fun!(buffer_views_address))
        .opaque_ptr("getter_owner", pq!(GetterOwner))
        .opaque_ptr("getter_child", pq!(GetterChild))
        .opaque_ptr("getter_leaf", pq!(GetterLeaf))
        // This fixture intentionally requests independently owned leaf copies.
        .expand(expand_return!(GetterLeaf).field_self_cloned())
        .function(fun!(owner_view_shared).expand_return(
            expand_return!(GetterOwner).field_self_into().view(
                prebindgen_c::COutputConfig::getter(
                    "getter_owner_child",
                    prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                ),
            ),
        ))
        .panic()
        .function(
            fun!(owner_view_reordered).expand_return(
                expand_return!(GetterOwner)
                    .view(prebindgen_c::COutputConfig::getter(
                        "getter_owner_child",
                        prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                    ))
                    .field_self_into(),
            ),
        )
        .panic()
        .function(fun!(owner_view_mutable).expand_return(
            expand_return!(GetterOwner).field_self_into().view(
                prebindgen_c::COutputConfig::getter(
                    "getter_owner_child_mut",
                    prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                ),
            ),
        ))
        .panic()
        .function(fun!(owner_view_optional).expand_return(
            expand_return!(GetterOwner).field_self_into().view(
                prebindgen_c::COutputConfig::getter(
                    "getter_owner_optional",
                    prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                ),
            ),
        ))
        .panic()
        .function(fun!(owner_view_optional_mut).expand_return(
            expand_return!(GetterOwner).field_self_into().view(
                prebindgen_c::COutputConfig::getter(
                    "getter_owner_optional_mut",
                    prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                ),
            ),
        ))
        .panic()
        .function(fun!(owner_view_maybe).expand_return(
            expand_return!(GetterOwner).field_self_into().view(
                prebindgen_c::COutputConfig::getter(
                    "getter_owner_child",
                    prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                ),
            ),
        ))
        .panic()
        .function(fun!(owner_view_from_temporary).expand_return(
            expand_return!(GetterOwner).field_self_into().view(
                prebindgen_c::COutputConfig::getter(
                    "getter_owner_child",
                    prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                ),
            ),
        ))
        .panic()
        .function(
            fun!(owner_view_checked).expand_return(
                expand_return!(GetterOwner)
                    .field_self_into()
                    .view(prebindgen_c::COutputConfig::getter(
                        "getter_owner_child",
                        prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                    ))
                    .field(fun!(owner_view_check)),
            ),
        )
        .function(
            fun!(owner_view_rollback).expand_return(
                expand_return!(GetterOwner)
                    .field_self_into()
                    .view(prebindgen_c::COutputConfig::getter(
                        "getter_owner_child",
                        prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Value),
                    ))
                    .field(fun!(owner_view_late)),
            ),
        )
        .expand(
            expand_return!(GetterChild)
                .field(fun!(getter_child_number))
                .field(fun!(getter_child_name)),
        )
        .function(
            fun!(getter_owner_new).expand_return(
                expand_return!(GetterOwner)
                    .field_self_into()
                    .field(fun!(getter_owner_child))
                    .field(fun!(getter_owner_leaf)),
            ),
        )
        .panic()
        .function(
            fun!(getter_owner_read).expand_return(
                expand_return!(GetterChild)
                    .field(fun!(getter_child_number))
                    .field(fun!(getter_child_name)),
            ),
        )
        .panic()
        .function(
            fun!(getter_owner_optional).expand_return(
                expand_return!(GetterChild)
                    .field(fun!(getter_child_number))
                    .field(fun!(getter_child_name)),
            ),
        )
        .panic()
        .function(fun!(getter_owner_id))
        .panic()
        .function(fun!(getter_owner_child))
        .panic()
        .function(fun!(getter_owner_optional_pointer))
        .panic()
        .function(fun!(getter_owner_child_matches))
        .panic()
        .function(fun!(getter_owner_child_mut))
        .panic()
        .function(fun!(getter_owner_optional_mut))
        .panic()
        .function(fun!(getter_owner_try_child_mut))
        .function(fun!(getter_owner_try_optional_mut))
        .function(fun!(getter_child_set_number))
        .panic()
        .function(fun!(getter_owner_try_child))
        .function(fun!(getter_owner_try_optional_child))
        .function(fun!(getter_static_child))
        .panic()
        .function(fun!(getter_child_number))
        .panic()
        .function(fun!(getter_child_name))
        .panic()
        .function(fun!(getter_leaf_id))
        .panic()
        .function(fun!(getter_counts))
        .panic()
        .function(
            fun!(getter_two_clones_new).expand_return(expand_return!(GetterOwner).view(
                prebindgen_c::COutputConfig::getter(
                    "getter_owner_leaf",
                    prebindgen_c::COutputConfig::combine([
                        prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Projected(
                            prebindgen_declarations::Projection::borrowed(),
                        )),
                        prebindgen_c::COutputConfig::Leaf(COutputLeafOp::Projected(
                            prebindgen_declarations::Projection::borrowed(),
                        )),
                    ]),
                ),
            )),
        )
        .panic()
        .function(
            fun!(getter_fields_new).expand_return(
                expand_return!(GetterOwner).field_self_into().fields(
                    fields!(getter_owner_details)
                        .field("text", expand_return!(String).field_self_cloned()),
                ),
            ),
        )
        .panic()
        .opaque_ptr("panic_output", pq!(CPanicOutput))
        .function(
            fun!(c_panic_output_new).expand_return(expand_return!(CPanicOutput).field_self_into()),
        )
        .function(fun!(c_plain_panic))
        .expand(expand_param!(Vec<i64>).variant_self())
        .source_named(cov_helpers::PREBINDGEN_OUT_DIR, "cov_helpers")
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .opaque_error(pq!(String), fun!(callback_return_error_message))
        .enum_type("callback_return_choice", pq!(CallbackReturnChoice))
        .opaque_ptr("callback_return_resource", pq!(CallbackReturnResource))
        .opaque_ptr("callback_return_job", pq!(CallbackReturnJob))
        .opaque_ptr("callback_return_handler", pq!(CallbackReturnHandler))
        .function(fun!(callback_return_i8))
        .panic()
        .function(fun!(callback_return_i16))
        .panic()
        .function(fun!(callback_return_f32))
        .panic()
        .function(fun!(callback_return_u128))
        .panic()
        .function(fun!(callback_return_i64))
        .panic()
        .function(fun!(callback_return_zero))
        .panic()
        .function(fun!(callback_return_bool))
        .panic()
        .function(fun!(callback_return_char))
        .panic()
        .function(fun!(callback_return_float))
        .panic()
        .function(fun!(callback_return_unsigned))
        .panic()
        .function(fun!(callback_return_wide))
        .panic()
        .function(fun!(callback_return_text))
        .panic()
        .function(fun!(callback_return_bytes))
        .panic()
        .function(fun!(callback_return_optional))
        .panic()
        .function(fun!(callback_return_vector))
        .panic()
        .function(fun!(callback_return_enum))
        .panic()
        .function(fun!(callback_return_resource_new))
        .panic()
        .function(fun!(callback_return_resource_live))
        .panic()
        .function(fun!(callback_return_owned))
        .panic()
        .function(fun!(callback_return_owned_optional))
        .panic()
        .function(fun!(callback_return_owned_vector))
        .panic()
        .function(fun!(callback_return_spawn))
        .panic()
        .function(fun!(callback_return_join))
        .panic()
        .function(fun!(callback_return_handler_new))
        .function(fun!(callback_return_handler_call))
        .panic()
        .function(fun!(callback_return_catch))
        .panic()
        .function(fun!(callback_return_handler_many).expand_param(
            "handlers",
            expand_param!(CallbackReturnHandler).variant(fun!(callback_return_handler_wrap)),
        ))
        .panic()
        .function(fun!(callback_return_char_catch))
        .panic()
        .function(fun!(callback_return_owned_vector_catch))
        .panic()
        .function(fun!(callback_return_unit))
        .panic()
        .function(fun!(callback_return_handler_value).expand_param(
            "handler",
            expand_param!(CallbackReturnHandler).variant(fun!(callback_return_handler_wrap)),
        ))
        .panic()
        .expand(expand_param!(CallbackReturnRecord).variant(fun!(callback_return_record_new)))
        .expand(
            expand_return!(CallbackReturnRecord).fields_into(fields!(callback_return_record_into)),
        )
        .function(fun!(callback_return_record))
        .panic()
        .expand(expand_param!(CallbackReturnPair).variant(fun!(callback_return_pair_new)))
        .expand(
            expand_param!(CallbackReturnBorrowedPair)
                .variant(fun!(callback_return_borrowed_pair_new)),
        )
        .function(fun!(callback_return_borrowed_pair_catch))
        .panic()
        .function(fun!(callback_return_resource_id))
        .panic()
        .function(fun!(callback_return_c_result))
        .function(fun!(callback_return_pair_catch))
        .panic()
        .function(
            fun!(api_record_new).expand_return(
                expand_return!(ApiRecord).fields_into(
                    fields!(api_record_into)
                        .field("omitted", expand_return!(OwnedResource))
                        .field("omitted_opt", expand_return!(OwnedResource))
                        .field("omitted_vec", expand_return!(OwnedResource)),
                ),
            ),
        )
        .opaque_error(syn::parse_quote!(ResultFailure), fun!(result_error_message))
        .expand(expand_param!(FixedCleanupRecord).variant(fun!(fixed_cleanup_new)))
        .expand(expand_param!(CleanupGroup).variant(fun!(cleanup_group_new)))
        .function(fun!(cleanup_group_call))
        .function(fun!(cleanup_optional_call))
        .function(fun!(fixed_cleanup_call))
        .expand(expand_param!(BufferInputRow).variant(fun!(buffer_row_new)))
        .function(fun!(buffer_rows_sum))
        .function(fun!(buffer_rows_optional))
        .function(
            fun!(buffer_rows_borrowed)
                .expand_param("rows", expand_param!(i64).variant(fun!(buffer_row_borrow))),
        )
        .function(fun!(buffer_rows_temporaries).expand_param(
            "rows",
            expand_param!(i64).variant(fun!(buffer_row_temporary)),
        ))
        .function(fun!(buffer_rows_views).expand_param(
            "rows",
            expand_param!(i64).variant(fun!(buffer_row_optional_views)),
        ))
        .function(fun!(buffer_rows_optional_temporaries).expand_param(
            "rows",
            expand_param!(i64).variant(fun!(buffer_row_optional_temporaries)),
        ))
        .function(
            fun!(buffer_rows_alternatives).expand_param(
                "rows",
                expand_param!(i64)
                    .variant(fun!(buffer_row_optional_views))
                    .variant(fun!(buffer_row_borrow)),
            ),
        )
        .function(
            fun!(buffer_rows_enum)
                .expand_param("rows", expand_param!(i64).variant(fun!(buffer_row_enum))),
        )
        .function(fun!(buffer_row_reset_counts))
        .panic()
        .function(fun!(buffer_row_constructor_calls))
        .panic()
        .function(fun!(buffer_row_function_calls))
        .panic()
        .opaque_error(syn::parse_quote!(StorageError), fun!(storage_error_message))
        .error("result_error", pq!(CResultError))
        .error("panic_error", pq!(CPanicError))
        .error("rich_error", pq!(CRichError))
        .error("drop_error", pq!(CDropError))
        .expand(expand_return!(CPanicOutput).field(fun!(c_panic_output_value)))
        .function(fun!(c_result_drop_panic))
        .function(fun!(c_result_error_drop))
        .function(fun!(c_result_panic_error))
        .function(fun!(c_result_rich_error))
        .function(fun!(c_result_optional_handle))
        .error("resource_error", pq!(CResourceError))
        .function(fun!(c_result_structured))
        .function(fun!(c_result_bool))
        .function(
            fun!(c_result_late_niche).expand_return(
                expand_return!(CResultPair).fields_into(fields!(c_result_pair_into)),
            ),
        )
        .function(fun!(c_result_resource_error))
        .function(fun!(collection_construct_all).expand_param(
            "values",
            expand_param!(CollectionItem).variant(fun!(collection_construct)),
        ))
        .panic()
        .function(fun!(collection_make_items).expand_return(
            expand_return!(CollectionItem).fields_into(fields!(collection_item_into)),
        ))
        .panic()
        .function(fun!(collection_bundle).expand_return(
            expand_return!(CollectionBundle).fields_into(fields!(collection_bundle_into)),
        ))
        .panic()
        .function(fun!(collection_optional_handles).callback_return())
        .panic()
        .function(fun!(collection_nested_handles).callback_return())
        .panic()
        .function(
            fun!(collection_numbers).expand_return(expand_return!(CollectionNumbers).fields(
                fields!(collection_numbers_view).field_override(
                    "values",
                    prebindgen_c::COutputConfig::Unary {
                        operation: COutputUnary::Sequence {
                            delivery: prebindgen_declarations::SequenceDelivery::Value,
                            mode: Some(prebindgen_declarations::ProjectionMode::Borrowed),
                        },
                        child: Box::new(prebindgen_c::COutputConfig::auto()),
                    },
                ),
            )),
        )
        .panic()
        .function(
            fun!(collection_resource_ids).input(
                "values",
                prebindgen_c::CInputConfig::Unary {
                    operation: CInputUnary::Sequence,
                    child: Box::new(prebindgen_c::CInputConfig::call(
                        "collection_resource_clone",
                    )),
                }
                .reconstruct(),
            ),
        )
        .panic()
        .function(fun!(collection_i64).callback_return())
        .panic()
        .function(
            fun!(collection_text)
                .expand_param("values", expand_param!(Vec<String>).variant_self())
                .callback_return(),
        )
        .panic()
        .function(fun!(collection_bytes).callback_return())
        .panic()
        .function(fun!(collection_nested).callback_return())
        .panic()
        .function(fun!(collection_options).callback_return())
        .panic()
        .function(fun!(collection_optional).callback_return())
        .panic()
        .function(fun!(collection_optional_items).callback_return())
        .panic()
        .function(fun!(collection_enum).callback_return())
        .panic()
        .function(fun!(collection_probe))
        .panic()
        .function(
            fun!(collection_borrow)
                .expand_return(expand_return!(&[i64]).field_self_cloned())
                .callback_return(),
        )
        .panic()
        .function(fun!(collection_slice).callback_return())
        .panic()
        .function(fun!(collection_resource_new))
        .panic()
        .function(fun!(collection_handles).callback_return())
        .opaque_ptr("alias_handler", pq!(AliasHandler))
        .expand(expand_param!(AliasPair).variant(fun!(alias_pair_new)))
        .function(fun!(alias_handler_new))
        .panic()
        .function(fun!(alias_handler_call))
        .function(fun!(alias_callback_rows))
        .function(fun!(collection_alias))
        .panic()
        .function(fun!(collection_result).callback_return())
        .function(fun!(collection_try_construct_all).expand_param(
            "values",
            expand_param!(CollectionItem).variant(fun!(collection_construct)),
        ))
        .function(fun!(collection_try_make_items).expand_return(
            expand_return!(CollectionItem).fields_into(fields!(collection_item_into)),
        ))
        .error("collection_error", pq!(CollectionError))
        .function(fun!(collection_fail))
        .function(fun!(collection_result_optional).callback_return())
        .function(
            fun!(sequence_late_drop)
                .callback_return_only()
                .expand_return(expand_return!(Vec<CPanicOutput>).field(fun!(sequence_late_view))),
        )
        .function(fun!(sequence_scalars).callback_return_only().expand_return(
            expand_return!(SequenceScalars).fields_into(fields!(sequence_scalars_into)),
        ))
        .panic()
        .function(
            fun!(sequence_parts).callback_return_only().expand_return(
                expand_return!(SequencePart).fields_into(fields!(sequence_part_into)),
            ),
        )
        .function(
            fun!(collection_late_drop)
                .expand_return(expand_return!(CPanicOutput).field(fun!(collection_late_values))),
        )
        .function(
            fun!(storage_put_slice)
                .expand_param("payloads", expand_param!(&[Payload]).reconstruct()),
        )
        .panic()
        .function(fun!(storage_get_vec).callback_return())
        .panic()
        .function(fun!(result_scalar))
        .function(fun!(result_unit))
        .function(fun!(result_optional))
        .function(fun!(result_text))
        .function(fun!(result_record))
        .function(fun!(result_owned))
        .function(
            fun!(result_other)
                .on_error(fun!(result_string_message))
                .expand_return(expand_return!(i64).field_self()),
        )
        .function(fun!(storage_try_with_label))
        .function(fun!(result_error_drops))
        .panic()
        .enum_type("priority", pq!(Priority))
        .opaque_ptr("enum_payload", pq!(PayloadHandle))
        .function(
            fun!(enum_payload_new).expand_return(expand_return!(PayloadHandle).field_self_into()),
        )
        .panic()
        .function(fun!(payload_priority))
        .panic()
        .enum_type("code", pq!(SparseCode))
        .enum_type("enum_names", pq!(EnumNames))
        .expand(expand_param!(EnumRecord).variant(fun!(enum_record_new)))
        .expand(expand_return!(EnumRecord).fields_into(fields!(enum_record_into)))
        .function(fun!(priority_weight))
        .panic()
        .function(fun!(priority_or))
        .panic()
        .function(fun!(sparse_echo))
        .panic()
        .function(fun!(sparse_optional))
        .panic()
        .function(fun!(sparse_nested))
        .panic()
        .function(fun!(sparse_ref))
        .panic()
        .function(fun!(sparse_borrowed))
        .panic()
        .function(fun!(enum_record_echo))
        .panic()
        .function(fun!(enum_names_echo))
        .panic()
        /* Unsupported: old C output naming or memory policy.
        .source_module(pq!(perftest_flat))
        */
                /* Unsupported: old C output naming or memory policy.
        .mangle_type_name(|base| format!("{base}_t"))
        */
                /* Unsupported: old C output naming or memory policy.
        .mangle_destructor(|base| format!("{base}_drop"))
        */
                /* Unsupported: old C output naming or memory policy.
        .mangle_callback(|bases| format!("closure_{}_t", bases.join("_")))
        */
                /* Unsupported: old C output naming or memory policy.
        .mangle_function(|n| n.to_string())
        */
                // The universal raw-memory freer for the malloc'd `(payload_t *, size_t)`
                // array returned by `storage_get_vec` (Vec<Payload>). The C side releases
                // each element's `label` with `payload_drop`, then frees the block with
                // this `perftest_free`. (Library-namespaced, like `sqlite3_free` /
                // `curl_free` — it MUST run inside this cdylib so the block is released on
                // the same heap it was allocated on, which a plain `free()` from the
                // consumer cannot guarantee across module/CRT boundaries.)
                /* Unsupported: old C output naming or memory policy.
        .free_memory_function("perftest_free")
        */
        .prefix("perftest");

    // `String` as an opaque handle: C holds it as `string_t *` (= `Box<String>`),
    // built by `string_new`, read via `string_len`, freed by `string_drop`. This is
    // what lets the FFI-safe `Payload` carry a heap string by opaque pointer.
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen.opaque_ptr(pq!(String));
    */

    // `Storage` as an opaque handle (`storage_t *` = `Box<Storage>`, `storage_drop`):
    // it owns the payload that the functions read/write.
    cbindgen = cbindgen.opaque_ptr("storage", pq!(Storage));

    cbindgen = cbindgen.opaque_ptr("payload_handler", pq!(PayloadHandler));
    cbindgen = cbindgen.opaque_ptr("payload_vec_handler", pq!(PayloadVecHandler));

    // The zero-copy, `#[repr(C)]` value struct. Emits a visible-field `payload_t`
    // mirror (`Option<Box<String>>` -> `string_t *label`) + a `Transmute` and a
    // compile-time size/align assert proving the reinterpret sound. Owned-ness is
    // INFERRED from the fields: `Payload` has an opaque-pointer `label`, so a by-value
    // consume (`storage_put_by_take`) reads the value out through a `*mut payload_t` and
    // nulls the moved-out `label` in place, making the caller's later free a no-op (no
    // `.owned()` modifier, no `Default` requirement — the `label` is nullable).
    //
    // `.assume_c_field_validity()` acknowledges the one gap the mirror policy
    // cannot close: `Payload::flag` is a `bool`, and the whole-struct
    // reinterpret gives no hook to normalise a byte outside `{0, 1}` that a C
    // caller wrote (#170 instance 3). This benchmark's C side writes the field
    // through `_Bool`, so it is in-domain by construction; a real binding should
    // prefer a `data_struct` field, which normalises per field.
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen
            .repr_c_struct(pq!(Payload))
            .assume_c_field_validity();
    */

    // Functions. `storage_new` returns a fresh handle (no fallible input). The others
    // take null-checked borrows / by-value consumes with no `Result`, so they `.panic()`
    // on a null pointer. The five `storage_put_*`/`storage_get_into_*` demonstrate the
    // distinct C parameter semantics (by-value consume, `const *` read, `*` read/write,
    // out-param-into-init, out-param-into-uninit).
    cbindgen = cbindgen.function(fun!(storage_new)).panic();
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen.function(pq!(storage_put_by_take)).panic();
    */
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen.function(pq!(storage_put_by_read)).panic();
    */
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen
            .function(pq!(storage_put_by_read_and_update))
            .panic();
    */
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen.function(pq!(storage_get_into_init)).panic();
    */
    cbindgen = cbindgen.function(fun!(string_new)).panic()/* C errors now return a status. */;
    cbindgen = cbindgen.function(fun!(string_len)).panic()/* C errors now return a status. */;

    // The Payload projection below copies the borrowed row into four scalars.
    // The handler retains the C context between calls.
    cbindgen = cbindgen
        .function(fun!(payload_handler_new))
        .panic()
        .function(fun!(storage_callback))
        .panic();

    // Copy the borrowed batch into owned rows. The C callback must call
    // perftest_payload_vec_handler_new_f_arg0_free on every delivery.
    cbindgen = cbindgen
        .function(
            fun!(payload_vec_handler_new).expand_param(
                "f",
                prebindgen_c::callback!(impl Fn(&[Payload]) + Send + Sync + 'static)
                    .expand_param(0, expand_return!(&[Payload]).field_self_cloned()),
            ),
        )
        .panic()
        .function(fun!(storage_callback_vec))
        .panic();

    // Reduced flat records now allow constructor selectors and field projections.
    cbindgen = cbindgen
        .opaque_ptr("blob", pq!(BlobValue))
        .opaque_ptr("report", pq!(Report))
        .opaque_ptr("report_struct", pq!(ReportStruct))
        .expand(
            expand_param!(Report)
                .variant_self()
                .variant(fun!(report_new)),
        )
        .expand(
            expand_return!(Report)
                .view(prebindgen_c::COutputConfig::getter(
                    "report_to_struct",
                    prebindgen_c::COutputConfig::Branch {
                        operation: COutputBranch::OwnedFields,
                        children: vec![prebindgen_c::COutputConfig::auto(); 3],
                    },
                ))
                .field_self(),
        )
        .function(fun!(blob_value_new))
        .panic()
        .function(fun!(blob_value_echo))
        .panic()
        .function(fun!(report_new))
        .panic()
        .function(fun!(report_into_struct))
        .panic();

    cbindgen = cbindgen
        .opaque_ptr("summary", pq!(Summary))
        .opaque_ptr("unsigned", pq!(Unsigned))
        .expand(
            expand_return!(Summary)
                .field(fun!(summary_count))
                .field(fun!(summary_total)),
        )
        .expand(
            expand_param!(Summary)
                .variant(fun!(summary_new))
                .variant_self(),
        )
        .expand(
            expand_return!(Stamp)
                .field(fun!(stamp_secs))
                .field(fun!(stamp_nanos)),
        )
        .expand(expand_return!(Payload).fields(fields!(payload_to_struct)))
        .expand(expand_param!(Payload).variant(fun!(payload_new)))
        .function(fun!(payload_new))
        .panic()
        .function(fun!(storage_with_payload))
        .panic()
        .function(fun!(summary_new))
        .panic()
        .function(fun!(summary_total_raw))
        .panic()
        .function(fun!(summary_total))
        .panic()
        .function(fun!(stamp_new))
        .panic()
        .function(fun!(unsigned_round_trip))
        .panic()
        .function(fun!(plain_note_echo))
        .panic()
        .function(fun!(unsigned_optional))
        .panic()
        .function(fun!(unsigned_data_maybe))
        .panic()
        .function(fun!(storage_get))
        .panic()
        .function(fun!(storage_put_opt))
        .panic()
        .opaque_ptr("archive", pq!(Archive))
        .function(fun!(archive_new))
        .panic()
        .function(fun!(archive_store))
        .panic()
        .function(fun!(archive_latest))
        .panic();
    cbindgen = cbindgen
        .function(fun!(report_label).expand_param(
            "report",
            expand_param!(Report).variant(fun!(report_from_summary)),
        ))
        .panic()
        .function(fun!(storage_summary_handle).expand_return(expand_return!(Summary).field_self()))
        .panic();
    for f in [
        fun!(storage_len),
        fun!(storage_contains),
        fun!(storage_total_len),
        fun!(storage_accumulate_lengths),
        fun!(storage_put_by_take),
        fun!(summary_merge),
        fun!(primitive_i8),
        fun!(primitive_i16),
        fun!(primitive_i32),
        fun!(primitive_i64),
        fun!(primitive_i128),
        fun!(primitive_isize),
        fun!(primitive_u8),
        fun!(primitive_u16),
        fun!(primitive_u32),
        fun!(primitive_u64),
        fun!(primitive_u128),
        fun!(primitive_usize),
        fun!(primitive_f32),
        fun!(primitive_f64),
        fun!(primitive_bool),
        fun!(primitive_char),
        fun!(primitive_unit),
    ] {
        cbindgen = cbindgen.function(f).panic();
    }
    cbindgen = cbindgen
        .opaque_ptr("owned_resource", pq!(OwnedResource))
        .expand(expand_param!(ResourceChoice).variant(fun!(resource_choice_new)))
        .opaque_ptr("niche_choice", pq!(NicheChoiceHandle))
        .expand(
            expand_param!(NicheChoiceHandle)
                .variant(fun!(niche_choice_new))
                .variant_self(),
        )
        .opaque_ptr("option_ctor", pq!(OptionCtor))
        .expand(
            expand_param!(OptionCtor)
                .variant(fun!(option_ctor_new))
                .variant_self(),
        )
        .opaque_ptr("option_choice", pq!(OptionChoice))
        .expand(
            expand_param!(OptionChoice)
                .variant(fun!(option_choice_new))
                .variant_self(),
        )
        .expand(expand_param!(OptionalFields).variant(fun!(optional_fields_new)))
        .expand(expand_return!(OptionalFields).fields_into(fields!(optional_fields_into)));
    for f in [
        fun!(resource_choice_id),
        fun!(option_ctor_new),
        fun!(option_ctor_id),
        fun!(option_nested_resource),
        fun!(option_nested_u32),
        fun!(niche_choice_new),
        fun!(niche_choice_id),
        fun!(option_str_echo),
        fun!(option_slice_echo),
        fun!(option_str_len),
        fun!(option_slice_len),
        fun!(option_string_len),
        fun!(option_i64_ref),
        fun!(option_choice_id),
        fun!(option_resource_pair),
        fun!(option_i64),
        fun!(option_char),
        fun!(option_u8),
        fun!(option_bool),
        fun!(option_text),
        fun!(option_bytes),
        fun!(option_unit),
        fun!(option_nested),
        fun!(option_nested_char),
        fun!(option_resource_new),
        fun!(option_resource_echo),
        fun!(option_resource_id),
        fun!(owned_resource_drops),
        fun!(optional_fields_echo),
    ] {
        cbindgen = cbindgen.function(f).panic();
    }
    for function in [
        fun!(shared_input_i8),
        fun!(shared_input_i16),
        fun!(shared_input_i32),
        fun!(shared_input_i64),
        fun!(shared_input_isize),
        fun!(shared_input_u16),
        fun!(shared_input_u32),
        fun!(shared_input_u64),
        fun!(shared_input_usize),
        fun!(shared_input_f32),
        fun!(shared_input_f64),
    ] {
        cbindgen = cbindgen.function(function).panic();
    }
    // These fixtures exercise explicit element conversion and visitor delivery.
    // Ordinary Vec outputs use inline native ownership instead.
    for ty in [
        pq!(Vec<i64>),
        pq!(Vec<usize>),
        pq!(Vec<String>),
        pq!(Vec<Vec<u8>>),
        pq!(Vec<Vec<i64>>),
        pq!(Vec<Option<i64>>),
        pq!(Vec<SparseCode>),
        pq!(Vec<char>),
        pq!(Vec<CollectionItem>),
        pq!(Vec<OwnedResource>),
        pq!(Vec<Vec<OwnedResource>>),
        pq!(Vec<SequenceScalars>),
        pq!(Vec<u128>),
        pq!(Vec<Payload>),
        pq!(Vec<CallbackReturnResource>),
    ] {
        cbindgen = cbindgen.output(prebindgen_c::COutputConfig::for_type(
            ty,
            prebindgen_c::COutputConfig::Unary {
                operation: COutputUnary::Sequence {
                    delivery: prebindgen_declarations::SequenceDelivery::Value,
                    mode: None,
                },
                child: Box::new(prebindgen_c::COutputConfig::auto()),
            },
        ));
    }
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    // Keep boxed String handles local to the direct record API. The other
    // examples still use their buffer and inline String representations.
    let mut labelled = prebindgen_c::Cbindgen::builder()
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .prefix("labelled")
        .opaque_ptr("string", pq!(String))
        .repr_c_struct("payload", pq!(LabelledPayload))
        .opaque_owned_struct(
            "batch",
            pq!(Vec<LabelledPayload>),
            prebindgen_c::OpaqueLayout::auto::<Vec<perftest_flat::LabelledPayload>>(),
        )
        .opaque_ptr("storage", pq!(LabelledStorage))
        .opaque_ptr("item_handler", pq!(LabelledPayloadHandler))
        .opaque_ptr("batch_handler", pq!(LabelledPayloadVecHandler))
        .function(fun!(string_new))
        .panic()
        .function(fun!(string_len))
        .panic()
        .function(fun!(labelled_storage_new).name("storage_new"))
        .panic()
        .function(fun!(labelled_storage_put_by_take).name("storage_put_by_take"))
        .panic()
        .function(fun!(labelled_storage_put_by_read).name("storage_put_by_read"))
        .panic()
        .function(
            fun!(labelled_storage_put_by_read_and_update).name("storage_put_by_read_and_update"),
        )
        .panic()
        .function(fun!(labelled_storage_get_into_init).name("storage_get_into_init"))
        .panic()
        .function(fun!(labelled_storage_get_into_uninit).name("storage_get_into_uninit"))
        .panic()
        .function(fun!(labelled_storage_put_slice).name("storage_put_slice"))
        .panic()
        .function(fun!(labelled_storage_get).name("storage_get"))
        .panic()
        .function(fun!(labelled_storage_get_vec).name("storage_get_vec"))
        .panic()
        .function(fun!(labelled_payload_handler_new).name("item_handler_new"))
        .panic()
        .function(fun!(labelled_payload_vec_handler_new).name("batch_handler_new"))
        .panic()
        .function(fun!(labelled_storage_callback).name("storage_callback"))
        .panic()
        .function(fun!(labelled_storage_callback_vec).name("storage_callback_vec"))
        .panic();
    if let Some(path) = std::env::var_os("PREBINDGEN_OPAQUE_LAYOUTS") {
        labelled = labelled.opaque_layouts_file(path);
    }
    let labelled = labelled.build().unwrap();
    labelled.write_rust(out.join("labelled.rs")).unwrap();
    labelled.write_header(out.join("labelled.h")).unwrap();

    let packet_layout = prebindgen_c::OpaqueLayout::auto::<perftest_flat::InlinePacket>();
    let owners = prebindgen_c::Cbindgen::builder()
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .prefix("owner")
        .opaque_owned_struct(
            "bytes",
            pq!(Vec<u8>),
            prebindgen_c::OpaqueLayout::auto::<Vec<u8>>(),
        )
        .opaque_owned_struct(
            "text",
            pq!(String),
            prebindgen_c::OpaqueLayout::auto::<String>(),
        )
        .opaque_owned_struct(
            "numbers",
            pq!(Vec<i64>),
            prebindgen_c::OpaqueLayout::auto::<Vec<i64>>(),
        )
        .opaque_owned_struct_with_empty(
            "packet",
            pq!(InlinePacket),
            packet_layout,
            fun!(inline_packet_empty),
        )
        .opaque_ptr("storage", pq!(Storage))
        .opaque_owned_struct(
            "payload",
            pq!(Payload),
            prebindgen_c::OpaqueLayout::auto::<perftest_flat::Payload>(),
        )
        .function(fun!(storage_new))
        .panic()
        .function(
            fun!(storage_put_by_take)
                .expand_param("payload", expand_param!(Payload).variant(fun!(payload_new))),
        )
        .panic()
        .function(fun!(payload_new))
        .panic()
        .function(fun!(payload_to_struct).expand_return(expand_return!(Payload).fields(fields!())))
        .panic()
        .function(fun!(storage_put_by_read))
        .panic()
        .function(fun!(storage_put_by_read_and_update))
        .panic()
        .function(fun!(storage_get_into_init))
        .panic()
        .function(fun!(storage_get_into_uninit))
        .panic()
        .function(fun!(payload_take_id))
        .panic()
        .function(fun!(uninit_write_address))
        .panic()
        .opaque_ptr("child", pq!(InlineChild))
        .opaque_ptr("boxed_numbers", pq!(Vec<i32>))
        .error_mapper(pq!(String), fun!(inline_packet_error));
    let mut owners = owners
        .function(fun!(shared_input_vector))
        .panic()
        .function(fun!(shared_input_string))
        .panic()
        .function(fun!(shared_input_bytes))
        .panic()
        .opaque_ptr("resource", pq!(OwnedResource))
        .function(fun!(collection_resource_new))
        .panic()
        .function(fun!(owned_resource_id))
        .panic()
        .function(fun!(owned_resource_drops))
        .panic()
        .function(fun!(inline_inputs_reset))
        .panic()
        .function(fun!(inline_inputs_empty_calls))
        .panic()
        .function(fun!(inline_inputs_constructor_calls))
        .panic()
        .function(fun!(inline_inputs_calls))
        .panic()
        .function(
            fun!(inline_inputs_mixed)
                .expand_param("rows", expand_param!(i64).variant(fun!(inline_input_mixed))),
        )
        .function(
            fun!(inline_inputs_pair)
                .expand_param("rows", expand_param!(i64).variant(fun!(inline_input_pair))),
        )
        .function(
            fun!(inline_inputs_optional)
                .expand_param("rows", expand_param!(i64).variant(fun!(inline_input_mixed))),
        )
        .function(fun!(inline_inputs_borrow).expand_param(
            "rows",
            expand_param!(usize).variant(fun!(inline_input_borrowed)),
        ))
        .function(fun!(inline_inputs_packets))
        .function(fun!(inline_inputs_bytes))
        .function(fun!(inline_inputs_texts))
        .expand(expand_param!(InlineCallbackRow).variant(fun!(inline_callback_row_new)))
        .function(fun!(inline_callback_rows))
        .function(fun!(inline_callback_optional))
        .function(fun!(inline_packet_bytes_address))
        .panic()
        .function(fun!(inline_packet_text_address))
        .panic()
        .enum_type("input_tag", pq!(InputTag))
        .function(
            fun!(enum_inputs_inline)
                .expand_param("rows", expand_param!(i64).variant(fun!(enum_input_inline))),
        )
        .function(fun!(enum_inputs_reset))
        .panic()
        .function(fun!(enum_inputs_constructors))
        .panic()
        .expand(expand_param!(InlineReturn).variant(fun!(inline_return_new)))
        .expand(expand_param!(InlineMixed).variant(fun!(inline_mixed_new)));
    for f in [
        fun!(inline_bytes),
        fun!(inline_text),
        fun!(inline_numbers),
        fun!(inline_text_new),
        fun!(inline_numbers_new),
        fun!(inline_bytes_capacity),
        fun!(inline_text_capacity),
        fun!(inline_numbers_capacity),
        fun!(inline_bytes_take),
        fun!(inline_text_take),
        fun!(inline_numbers_take),
        fun!(inline_bytes_alias),
        fun!(inline_packet_new),
        fun!(inline_packet_len),
        fun!(inline_packet_ref),
        fun!(inline_child_id),
        fun!(inline_packet_take),
        fun!(inline_packet_drops),
        fun!(inline_packet_optional),
        fun!(inline_packet_callback),
        fun!(inline_bytes_callback),
        fun!(inline_return_catch),
        fun!(inline_rows_catch),
        fun!(inline_mixed_rows_sum),
        fun!(inline_boxed_numbers_new),
        fun!(inline_boxed_numbers_len),
        fun!(inline_boxed_numbers_take),
        fun!(inline_packets_take),
    ] {
        owners = owners.function(f).panic();
    }
    owners = owners
        .function(
            fun!(mutable_bytes_vector_expanded).expand_return(
                expand_return!(Vec<u8>)
                    .field_self_into()
                    .field(prebindgen_c::Cbindgen::owned_view_mut("bytes")),
            ),
        )
        .function(
            fun!(inline_packet_result).expand_return(
                expand_return!(InlinePacket)
                    .field_self_into()
                    .field(fun!(inline_packet_panic)),
            ),
        )
        .function(
            fun!(inline_bytes_new).expand_return(
                expand_return!(Vec<u8>)
                    .field_self_into()
                    .field(prebindgen_c::Cbindgen::owned_view("bytes"))
                    .field(prebindgen_c::Cbindgen::owned_len("bytes")),
            ),
        );
    owners = owners
        .function(
            fun!(inline_bytes_mutable).expand_return(
                expand_return!(Vec<u8>)
                    .field_self_into()
                    .field(fun!(inline_bytes_clear)),
            ),
        )
        .panic();
    owners = owners.function(fun!(inline_packets_rows).output(
        prebindgen_c::COutputConfig::combine([
            prebindgen_c::COutputConfig::getter(
                "inline_packets_getter",
                prebindgen_c::COutputConfig::Unary {
                    operation: COutputUnary::Sequence {
                        delivery: prebindgen_declarations::SequenceDelivery::Value,
                        mode: None,
                    },
                    child: Box::new(prebindgen_c::COutputConfig::auto()),
                },
            ),
            prebindgen_c::COutputConfig::getter(
                "inline_packets_late",
                prebindgen_c::COutputConfig::auto(),
            ),
        ]),
    ));
    let mut owners = owners;
    if let Some(path) = std::env::var_os("PREBINDGEN_OPAQUE_LAYOUTS") {
        owners = owners.opaque_layouts_file(path);
    }
    println!("cargo:rerun-if-env-changed=PREBINDGEN_OPAQUE_LAYOUTS");
    if let Some(path) = std::env::var_os("PREBINDGEN_OPAQUE_LAYOUTS") {
        println!(
            "cargo:rerun-if-changed={}",
            std::path::Path::new(&path).display()
        );
    }
    let owners = owners.build().expect("native inline owner bindings");
    owners.write_rust(out.join("owners.rs")).unwrap();
    owners.write_header(out.join("owners.h")).unwrap();
    if let Some(path) = std::env::var_os("PREBINDGEN_OPAQUE_LAYOUTS") {
        cbindgen = cbindgen.opaque_layouts_file(path);
    }
    let mut prepared = enum_inputs(cbindgen)
        .function(fun!(scoped_input_new))
        .panic()
        .function(fun!(scoped_input_id))
        .panic()
        .function(fun!(scoped_input_drops))
        .panic()
        .function(fun!(scoped_input_pair))
        .panic()
        .function(
            fun!(scoped_input_select).expand_param(
                "other",
                expand_param!(&OwnedResource)
                    .variant_with(
                        prebindgen_c::CInputConfig::call("scoped_input_from_text").reconstruct(),
                    )
                    .variant_self(),
            ),
        )
        .panic()
        .function(fun!(scoped_input_failure).expand_param(
            "second",
            prebindgen_c::CInputConfig::constructor(
                "scoped_input_checked",
                [
                    prebindgen_c::CInputConfig::constructor(
                        "scoped_input_mode",
                        [prebindgen_c::CInputConfig::Leaf(CInputLeafOp::Value)],
                    ),
                    prebindgen_c::CInputConfig::Leaf(CInputLeafOp::Value),
                ],
            ),
        ))
        .prepare()
        .expect("prepare supported declarations");
    assert_eq!(
        prepared
            .function("canonical_millis_echo")
            .unwrap()
            .metadata
            .bindings
            .len(),
        3
    );
    for name in ["scoped_input_pair", "scoped_input_failure"] {
        let ty = prepared.function(name).unwrap().params[0].ty.ty.clone();
        let leaf = prebindgen_declarations::Codec::input_leaf(
            &prebindgen_c::CCodec::raw(),
            prebindgen_declarations::InputLeaf::new(
                &prepared,
                &ty,
                &(),
                syn::parse_quote!(scoped_first),
                syn::parse_quote!(scoped_first_value),
                &Default::default(),
            ),
        )
        .unwrap();
        prebindgen_declarations::bind_prepared_input(
            &mut prepared.function_mut(name).unwrap().metadata.bindings[0],
            0,
            leaf,
        )
        .unwrap();
    }
    let generation = prebindgen_c::generate(&prepared).expect("generate mixed input declarations");
    generation.write_rust(out.join("bindings.rs")).unwrap();
    generation.write_header(out.join("bindings.h")).unwrap();
}

fn enum_inputs(generator: prebindgen_c::Cbindgen) -> prebindgen_c::Cbindgen {
    generator
        .enum_type("input_tag", pq!(InputTag))
        .function(
            fun!(enum_inputs_take)
                .expand_param("rows", expand_param!(i64).variant(fun!(enum_input_owned))),
        )
        .function(fun!(enum_inputs_borrow).expand_param(
            "rows",
            expand_param!(i64).variant(fun!(enum_input_borrowed)),
        ))
        .function(fun!(enum_inputs_optional).expand_param(
            "rows",
            expand_param!(i64).variant(fun!(enum_input_optional)),
        ))
        .function(
            fun!(enum_inputs_alternatives).expand_param(
                "rows",
                expand_param!(i64)
                    .variant(fun!(enum_input_owned))
                    .variant(fun!(enum_input_borrowed)),
            ),
        )
        .function(fun!(enum_inputs_reset))
        .panic()
        .function(fun!(enum_inputs_constructors))
        .panic()
        .function(fun!(enum_inputs_calls))
        .panic()
}

fn c_output_rows() -> prebindgen_c::COutputConfig {
    prebindgen_c::COutputConfig::Unary {
        operation: COutputUnary::Sequence {
            delivery: prebindgen_declarations::SequenceDelivery::Value,
            mode: None,
        },
        child: Box::new(prebindgen_c::COutputConfig::auto()),
    }
}
fn c_output_nested_rows() -> prebindgen_c::COutputConfig {
    prebindgen_c::COutputConfig::Unary {
        operation: COutputUnary::Sequence {
            delivery: prebindgen_declarations::SequenceDelivery::Value,
            mode: None,
        },
        child: Box::new(c_output_rows()),
    }
}
