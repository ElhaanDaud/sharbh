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
#define SRX_MLDSA65_VK_BYTES 1952u
#define SRX_MLDSA65_SK_BYTES 4032u
#define SRX_MLDSA65_SIG_BYTES 3309u
#define SRX_MLDSA65_KEYGEN_SEED_BYTES 32u
#define SRX_MLDSA65_SIGN_RAND_BYTES 32u
#define SRX_MLDSA65_MAX_CTX_BYTES 255u
#define SRX_XWING_COMPONENT_BYTES 32u
#define SRX_XWING_SS_BYTES 32u
#define SRX_HOST_SLAB_MAX_SLOTS 64u
#define SRX_HOST_SLAB_SLOT_BYTES 4096u
#define SRX_COMPSIG_KEYGEN_SEED_BYTES 64u
#define SRX_COMPSIG_SIGN_RAND_BYTES 64u
#define SRX_COMPSIG_VK_BYTES 1984u
#define SRX_COMPSIG_SK_BYTES 4064u
#define SRX_COMPSIG_SIG_BYTES 3405u

typedef struct srx_pqc_slab srx_pqc_slab_t;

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
uint8_t srx_pqc_mldsa65_keypair(
    const uint8_t seed32[SRX_MLDSA65_KEYGEN_SEED_BYTES],
    uint8_t vk_out[SRX_MLDSA65_VK_BYTES],
    uint8_t sk_out[SRX_MLDSA65_SK_BYTES]
);
uint8_t srx_pqc_mldsa65_sign(
    const uint8_t sk[SRX_MLDSA65_SK_BYTES],
    const uint8_t *msg,
    size_t msg_len,
    const uint8_t *ctx,
    size_t ctx_len,
    const uint8_t rand32[SRX_MLDSA65_SIGN_RAND_BYTES],
    uint8_t sig_out[SRX_MLDSA65_SIG_BYTES]
);
uint8_t srx_pqc_mldsa65_verify(
    const uint8_t vk[SRX_MLDSA65_VK_BYTES],
    const uint8_t *msg,
    size_t msg_len,
    const uint8_t *ctx,
    size_t ctx_len,
    const uint8_t sig[SRX_MLDSA65_SIG_BYTES]
);
uint8_t srx_pqc_xwing_combine(
    const uint8_t ss_m[SRX_XWING_COMPONENT_BYTES],
    const uint8_t ss_x[SRX_XWING_COMPONENT_BYTES],
    const uint8_t ct_x[SRX_XWING_COMPONENT_BYTES],
    const uint8_t pk_x[SRX_XWING_COMPONENT_BYTES],
    uint8_t out[SRX_XWING_SS_BYTES]
);
srx_pqc_slab_t *srx_pqc_slab_create(size_t slot_count);
uint64_t srx_pqc_slab_alloc(
    srx_pqc_slab_t *slab,
    uint32_t task_id,
    const uint8_t *secret,
    size_t len
);
uint8_t srx_pqc_slab_ct_eq(
    const srx_pqc_slab_t *slab,
    uint64_t handle,
    const uint8_t *probe,
    size_t len
);
uint8_t srx_pqc_slab_revoke_and_zeroize(srx_pqc_slab_t *slab, uint64_t handle);
uint32_t srx_pqc_slab_reap_task(srx_pqc_slab_t *slab, uint32_t task_id);
void srx_pqc_slab_destroy(srx_pqc_slab_t *slab);
uint8_t srx_pqc_compsig_keypair(
    const uint8_t seed64[SRX_COMPSIG_KEYGEN_SEED_BYTES],
    uint8_t vk_out[SRX_COMPSIG_VK_BYTES],
    uint8_t sk_out[SRX_COMPSIG_SK_BYTES]
);
uint8_t srx_pqc_compsig_sign(
    const uint8_t sk[SRX_COMPSIG_SK_BYTES],
    const uint8_t *msg,
    size_t msg_len,
    const uint8_t *ctx,
    size_t ctx_len,
    const uint8_t rand64[SRX_COMPSIG_SIGN_RAND_BYTES],
    uint8_t sig_out[SRX_COMPSIG_SIG_BYTES]
);
uint8_t srx_pqc_compsig_verify(
    const uint8_t vk[SRX_COMPSIG_VK_BYTES],
    const uint8_t *msg,
    size_t msg_len,
    const uint8_t *ctx,
    size_t ctx_len,
    const uint8_t sig[SRX_COMPSIG_SIG_BYTES]
);

#endif /* SRX_PQC_SYS_H */
