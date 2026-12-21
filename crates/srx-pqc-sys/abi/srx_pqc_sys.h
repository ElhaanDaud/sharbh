#ifndef SRX_PQC_SYS_H
#define SRX_PQC_SYS_H

#include <stddef.h>
#include <stdint.h>

#define SRX_PQC_ABI_VERSION 1u
#define SRX_OID_MLDSA65_ED25519_SHA512 "1.3.6.1.5.5.7.6.48"
#define SRX_COMPSIG_MLDSA65_ED25519_LABEL "COMPSIG-MLDSA65-Ed25519-SHA512"
#define SRX_XWING_LABEL_LEN 6u
#define SRX_X25519MLKEM768_CLIENT_SHARE_BYTES 1216u
#define SRX_X25519MLKEM768_SERVER_SHARE_BYTES 1120u
#define SRX_MLKEM768_EK_BYTES 1184u
#define SRX_MLKEM768_DK_BYTES 2400u
#define SRX_MLKEM768_CT_BYTES 1088u
#define SRX_MLKEM768_SS_BYTES 32u
#define SRX_MLKEM768_KEYGEN_SEED_BYTES 64u
#define SRX_MLKEM768_ENCAP_SEED_BYTES 32u

typedef struct srx_pqc_suite_meta {
    uint32_t abi_version;
    uint32_t client_share_bytes;
    uint32_t server_share_bytes;
    uint32_t xwing_label_len;
    uint8_t xwing_label[6];
    uint8_t reserved[2];
} srx_pqc_suite_meta_t;

_Static_assert(sizeof(srx_pqc_suite_meta_t) == 24u, "srx_pqc_suite_meta_t size");
_Static_assert(offsetof(srx_pqc_suite_meta_t, xwing_label) == 16u, "xwing_label offset");

uint32_t srx_pqc_abi_version(void);
void srx_pqc_zeroize(uint8_t *ptr, size_t len);
uint8_t srx_pqc_ct_eq(const uint8_t *a, const uint8_t *b, size_t len);
uint8_t srx_pqc_suite_metadata(srx_pqc_suite_meta_t *out);
uint8_t srx_pqc_mlkem768_keypair(
    const uint8_t seed64[SRX_MLKEM768_KEYGEN_SEED_BYTES],
    uint8_t ek_out[SRX_MLKEM768_EK_BYTES],
    uint8_t dk_out[SRX_MLKEM768_DK_BYTES]
);
uint8_t srx_pqc_mlkem768_encapsulate(
    const uint8_t ek[SRX_MLKEM768_EK_BYTES],
    const uint8_t seed32[SRX_MLKEM768_ENCAP_SEED_BYTES],
    uint8_t ct_out[SRX_MLKEM768_CT_BYTES],
    uint8_t ss_out[SRX_MLKEM768_SS_BYTES]
);
uint8_t srx_pqc_mlkem768_decapsulate(
    const uint8_t dk[SRX_MLKEM768_DK_BYTES],
    const uint8_t ct[SRX_MLKEM768_CT_BYTES],
    uint8_t ss_out[SRX_MLKEM768_SS_BYTES]
);

#endif /* SRX_PQC_SYS_H */
