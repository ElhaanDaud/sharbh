#include "srx_mobile.h"

#include <assert.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>

static void *worker_thread(void *arg) {
    (void)arg;
    uint64_t handle = srx_mobile_create();
    assert(handle != 0);

    /* Ping variant index 0 in postcard encoding. */
    uint8_t ping_frame[1] = {0};
    uint8_t *out_ptr = NULL;
    size_t out_len = 0;
    int32_t rc = srx_mobile_send_frame(handle, ping_frame, sizeof(ping_frame), &out_ptr, &out_len);
    assert(rc == SRX_MOBILE_OK);
    assert(out_ptr != NULL && out_len > 0);
    srx_mobile_free_buf(out_ptr, out_len);

    assert(srx_mobile_lifecycle(handle, SRX_LIFECYCLE_NETWORK_CHANGE) == SRX_MOBILE_OK);
    out_ptr = NULL;
    out_len = 0;
    assert(srx_mobile_poll_event(handle, &out_ptr, &out_len) == SRX_MOBILE_OK);
    assert(out_ptr != NULL && out_len > 0);
    srx_mobile_free_buf(out_ptr, out_len);

    assert(srx_mobile_lifecycle(handle, SRX_LIFECYCLE_SUSPEND_NOW) == SRX_MOBILE_OK);
    assert(srx_mobile_destroy(handle) == SRX_MOBILE_OK);
    return NULL;
}

int main(void) {
    assert(srx_abi_version() == 1U);
    assert(srx_mobile_destroy(0) == SRX_MOBILE_ERR_INVALID_HANDLE);
    assert(srx_mobile_lifecycle(0, SRX_LIFECYCLE_FOREGROUND) == SRX_MOBILE_ERR_INVALID_HANDLE);

    uint64_t h = srx_mobile_create();
    assert(h != 0);

    /* Invalid decode sets last_error cleanly. */
    uint8_t bad[4] = {0xff, 0xff, 0xff, 0xff};
    uint8_t *out_ptr = NULL;
    size_t out_len = 0;
    assert(srx_mobile_send_frame(h, bad, sizeof(bad), &out_ptr, &out_len) == SRX_MOBILE_ERR_DECODE);
    assert(srx_mobile_last_error(h, &out_ptr, &out_len) == SRX_MOBILE_OK);
    assert(out_ptr != NULL && out_len > 0);
    srx_mobile_free_buf(out_ptr, out_len);

    /* Null pointer guards. */
    assert(srx_mobile_send_frame(h, NULL, 1, &out_ptr, &out_len) == SRX_MOBILE_ERR_INVALID_ARG);
    assert(srx_mobile_poll_event(h, NULL, &out_len) == SRX_MOBILE_ERR_INVALID_ARG);
    assert(srx_mobile_destroy(h) == SRX_MOBILE_OK);
    assert(srx_mobile_destroy(h) == SRX_MOBILE_ERR_INVALID_HANDLE);

    pthread_t threads[8];
    for (int i = 0; i < 8; i++) {
        assert(pthread_create(&threads[i], NULL, worker_thread, NULL) == 0);
    }
    for (int i = 0; i < 8; i++) {
        assert(pthread_join(threads[i], NULL) == 0);
    }

    printf("c_abi_harness OK: 8 symbols verified across 8 threads\n");
    return 0;
}
