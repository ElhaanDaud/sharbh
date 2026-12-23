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
#define SRX_MCU_VAULT_MAX_SLOTS 4u
#define SRX_MCU_VAULT_SLOT_BYTES 4096u
#define SRX_MCU_VAULT_SRAM_BUDGET_BYTES 24576u
#define SRX_MCU_ARCH_CORTEX_M33_THUMB2 1u
#define SRX_MCU_ARCH_HAZARD3_RV32IMAC 2u
#define SRX_OID_SLHDSA_SHAKE_192S "2.16.840.1.101.3.4.3.28"
#define SRX_SLHDSA_SHAKE_192S_PK_BYTES 48u
#define SRX_SLHDSA_SHAKE_192S_SIG_BYTES 16224u
#define SRX_SLHDSA_MAX_CTX_BYTES 255u

typedef struct srx_pqc_slab srx_pqc_slab_t;

typedef struct srx_pqc_mcu_slot_meta {
    uint32_t generation;
    uint32_t task_id;
    uint16_t len;
    uint8_t state;
    uint8_t reserved;
} srx_pqc_mcu_slot_meta_t;

_Static_assert(sizeof(srx_pqc_mcu_slot_meta_t) == 12u, "srx_pqc_mcu_slot_meta_t size");

typedef struct srx_pqc_mcu_vault {
    uint32_t magic;
    uint32_t next_generation;
    uint8_t arch;
    uint8_t hw_locked;
    uint8_t active_slots;
    uint8_t reserved;
    srx_pqc_mcu_slot_meta_t meta[SRX_MCU_VAULT_MAX_SLOTS];
    uint32_t pad;
    uint8_t slots[SRX_MCU_VAULT_MAX_SLOTS][SRX_MCU_VAULT_SLOT_BYTES];
} srx_pqc_mcu_vault_t;

_Static_assert(sizeof(srx_pqc_mcu_vault_t) == 16448u, "srx_pqc_mcu_vault_t size");
_Static_assert(
    sizeof(srx_pqc_mcu_vault_t) <= SRX_MCU_VAULT_SRAM_BUDGET_BYTES,
    "srx_pqc_mcu_vault_t exceeds 24 KiB SRAM budget"
);
_Static_assert(offsetof(srx_pqc_mcu_vault_t, slots) == 64u, "srx_pqc_mcu_vault_t slots offset");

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
uint8_t srx_pqc_mcu_vault_init(srx_pqc_mcu_vault_t *vault, uint8_t arch, uint8_t hw_locked);
uint64_t srx_pqc_mcu_vault_alloc(
    srx_pqc_mcu_vault_t *vault,
    uint32_t task_id,
    const uint8_t *secret,
    size_t len
);
uint8_t srx_pqc_mcu_vault_ct_eq(
    const srx_pqc_mcu_vault_t *vault,
    uint64_t handle,
    const uint8_t *probe,
    size_t len
);
uint8_t srx_pqc_mcu_vault_revoke_and_zeroize(srx_pqc_mcu_vault_t *vault, uint64_t handle);
uint32_t srx_pqc_mcu_vault_reap_task(srx_pqc_mcu_vault_t *vault, uint32_t task_id);
void srx_pqc_mcu_vault_zeroize_all(srx_pqc_mcu_vault_t *vault);
uint8_t srx_pqc_slhdsa_shake_192s_verify(
    const uint8_t vk[SRX_SLHDSA_SHAKE_192S_PK_BYTES],
    const uint8_t *msg,
    size_t msg_len,
    const uint8_t *ctx,
    size_t ctx_len,
    const uint8_t sig[SRX_SLHDSA_SHAKE_192S_SIG_BYTES]
);

#endif /* SRX_PQC_SYS_H */
