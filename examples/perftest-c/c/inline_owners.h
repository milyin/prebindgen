#include "owners.h"
_Static_assert(sizeof(owner_bytes)==3*sizeof(uintptr_t),"native Vec carrier layout");
_Static_assert(_Alignof(owner_bytes)==_Alignof(uintptr_t),"native Vec carrier alignment");
static owner_bytes return_inline_bytes(void *context,owner_bytes bytes) {
    (void)context;
    assert(owner_bytes_len(&bytes)==3);
    return bytes; /* Move ownership back to Rust, without a C allocation. */
}
static owner_packet return_inline_packet(void *context,owner_packet packet) {
    (void)context;
    assert(owner_inline_child_id(owner_inline_packet_ref(&packet))==42);
    return packet;
}
static void check_inline_owners(void) {
    owner_buffer_view view={0}; uintptr_t len=0;
    owner_bytes bytes=owner_inline_bytes_new(&view,&len);
    assert(len==3 && view.len==3 && memcmp(view.data,"a\0b",3)==0);
    assert(view.data==owner_bytes_view(&bytes).data);
    assert(owner_inline_bytes_capacity(&bytes)==4096);
    assert(owner_inline_bytes_take(&bytes)==4096);
    assert(owner_bytes_len(&bytes)==0);
    owner_drop_bytes(&bytes);owner_drop_bytes(&bytes);
    owner_text text=owner_inline_text_new();
    assert(owner_text_len(&text)==strlen("héllo"));
    assert(owner_inline_text_capacity(&text)==4096);
    assert(owner_inline_text_take(&text)==4096);
    owner_drop_text(&text);owner_drop_text(&text);
    owner_boxed_numbers *boxed=owner_inline_boxed_numbers_new();
    assert(owner_inline_boxed_numbers_len(boxed)==2);
    assert(owner_inline_boxed_numbers_take(boxed)==16);
    owner_numbers numbers=owner_inline_numbers_new();
    assert(owner_numbers_len(&numbers)==2);
    assert(*owner_numbers_get(&numbers,1)==9);
    assert(owner_inline_numbers_capacity(&numbers)==4096);
    assert(owner_inline_numbers_take(&numbers)==16);
    owner_drop_numbers(&numbers);
    uintptr_t before=owner_inline_packet_drops();
    owner_packet packet=owner_inline_packet_new();
    assert(owner_inline_child_id(owner_inline_packet_ref(&packet))==42);
    assert(owner_inline_packet_take(&packet)==4096);
    owner_drop_packet(&packet);owner_drop_packet(&packet);
    assert(owner_inline_packet_drops()==before+1);
    assert(owner_inline_packet_optional(0,&packet)==0);owner_drop_packet(&packet);
    assert(owner_inline_packet_optional(1,&packet)==1);owner_drop_packet(&packet);
    assert(owner_inline_packet_drops()==before+2);
    assert(owner_inline_packet_callback((owner_inline_packet_callback_callback){.run=return_inline_packet})==4096);
    assert(owner_inline_packet_drops()==before+3);
    assert(owner_inline_bytes_callback((owner_inline_bytes_callback_callback){.run=return_inline_bytes})==4096);
    memset(&packet,42,sizeof(packet));owner_packet unchanged=packet;
    char *error=NULL;
    assert(!owner_inline_packet_result(&packet,&len,&error));
    assert(error!=NULL && memcmp(&packet,&unchanged,sizeof(packet))==0);
    owner_free_error(error);
    assert(owner_inline_packet_drops()==before+4);
    owner_packet inputs[2]={owner_inline_packet_new(),owner_inline_packet_new()};
    owner_inline_packets_take_p0_w1_row input_rows[]={{&inputs[0]},{&inputs[1]}};
    assert(owner_inline_packets_take((owner_inline_packets_take_p0_w1_rows){input_rows,2})==6);
    owner_drop_packet(&inputs[0]);owner_drop_packet(&inputs[1]);
    assert(owner_inline_packet_drops()==before+6);
    owner_inline_packets_rows_ret_w3_rows output_rows={0};
    error=NULL;
    assert(!owner_inline_packets_rows(&output_rows,&len,&error));
    assert(error!=NULL);owner_free_error(error);
    assert(owner_inline_packet_drops()==before+8);
    puts("C inline owners PASS: retained allocation/capacity, views, typed drop, moves, callbacks and rollback");
}

static void check_payload(const owner_payload *payload, int64_t id, int32_t seq,
                          double value, uint8_t flag) {
    int32_t actual_seq;
    double actual_value;
    uint8_t actual_flag;
    assert(owner_payload_to_struct(payload, &actual_seq, &actual_value, &actual_flag) == id);
    assert(actual_seq == seq && actual_value == value && actual_flag == flag);
}

static void check_initialized_storage(void) {
    owner_storage *storage = owner_storage_new();
    owner_payload slot = owner_payload_new(99, 9, -1.5, 0);
    assert(!owner_storage_get_into_init(storage, &slot));
    check_payload(&slot, 99, 9, -1.5, 0);

    owner_payload caller = owner_payload_new(8, 41, 2.5, 1);
    owner_storage_put_by_read(storage, &caller);
    check_payload(&caller, 8, 41, 2.5, 1);
    assert(owner_storage_get_into_init(storage, &slot));
    check_payload(&slot, 8, 41, 2.5, 1);

    /* A stale copy from the shared read must not pass the update check. */
    owner_storage_put_by_take(storage, 7, 3, 0.5, 0);
    assert(owner_storage_get_into_init(storage, &slot));
    check_payload(&slot, 7, 3, 0.5, 0);

    owner_storage_put_by_read_and_update(storage, &caller);
    check_payload(&caller, 8, 42, 2.5, 1);
    assert(owner_storage_get_into_init(storage, &slot));
    check_payload(&slot, 8, 41, 2.5, 1);
    assert(owner_payload_take_id(&slot) == 8);

    assert(owner_storage_get_into_uninit(storage, &slot));
    check_payload(&slot, 8, 41, 2.5, 1);
    owner_drop_payload(&slot);
    owner_drop_payload(&caller);
    owner_drop_storage(storage);
    puts("C initialized storage PASS: shared read, in-place update, replacement and reuse");
}

static void check_uninit_storage(void) {
    owner_storage *storage = owner_storage_new();
    owner_payload untouched;
    memset(&untouched, 0xa5, sizeof(untouched));
    unsigned char before[sizeof(untouched)];
    memcpy(before, &untouched, sizeof(before));
    assert(!owner_storage_get_into_uninit(storage, &untouched));
    assert(memcmp(before, &untouched, sizeof(before)) == 0);

    owner_storage_put_by_take(storage, 42, 3, 1.5, 1);
    owner_payload payload;
    assert(owner_storage_get_into_uninit(storage, &payload));
    assert(owner_payload_take_id(&payload) == 42);
    assert(owner_storage_get_into_uninit(storage, &payload));
    owner_drop_payload(&payload);
    owner_drop_storage(storage);

    uintptr_t address;
    owner_uninit_write_address(&address);
    assert(address == (uintptr_t)&address);
    puts("C MaybeUninit storage PASS: conditional initialization, consumption, reuse and caller address");
}
