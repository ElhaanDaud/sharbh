#ifndef SRX_MOBILE_H
#define SRX_MOBILE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Status codes returned by srx_mobile_* functions. */
#define SRX_MOBILE_OK 0
#define SRX_MOBILE_ERR_INVALID_HANDLE -1
#define SRX_MOBILE_ERR_INVALID_ARG -2
#define SRX_MOBILE_ERR_DECODE -3
#define SRX_MOBILE_ERR_INTERNAL -4
#define SRX_MOBILE_ERR_PANIC -5

/* Host lifecycle phases passed to srx_mobile_lifecycle. */
#define SRX_LIFECYCLE_FOREGROUND 0
#define SRX_LIFECYCLE_BACKGROUND_GRACE 1
#define SRX_LIFECYCLE_SUSPEND_NOW 2
#define SRX_LIFECYCLE_NETWORK_CHANGE 3

/* Frozen 8-symbol pure C-ABI for unified Phone, Tablet, and TV bindings. */
uint32_t srx_abi_version(void);
uint64_t srx_mobile_create(void);
int32_t srx_mobile_destroy(uint64_t handle);
int32_t srx_mobile_send_frame(
    uint64_t handle,
    const uint8_t *ptr,
    size_t len,
    uint8_t **out_ptr,
    size_t *out_len);
int32_t srx_mobile_poll_event(
    uint64_t handle,
    uint8_t **out_ptr,
    size_t *out_len);
int32_t srx_mobile_lifecycle(uint64_t handle, uint8_t phase);
int32_t srx_mobile_last_error(
    uint64_t handle,
    uint8_t **out_ptr,
    size_t *out_len);
void srx_mobile_free_buf(uint8_t *ptr, size_t len);

#ifdef __cplusplus
}
#endif

#endif /* SRX_MOBILE_H */
