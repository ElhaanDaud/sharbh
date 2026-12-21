/*
 * End-to-end strict ISO C11 link-and-run harness for srx-pqc-sys (`G17.3`).
 */

#include "srx_pqc_sys.h"

#include <stdint.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    srx_pqc_suite_meta_t meta;
    const uint8_t expected_label[SRX_XWING_LABEL_LEN] = {
        0x5cu, 0x2eu, 0x2fu, 0x2fu, 0x5eu, 0x5cu
    };
    uint8_t secret[64];
    uint8_t a[32];
    uint8_t b[32];
    size_t i = 0u;

    if (srx_pqc_abi_version() != SRX_PQC_ABI_VERSION) {
        fprintf(stderr, "abi version mismatch\n");
        return 1;
    }
    if (srx_pqc_suite_metadata(NULL) != 0u) {
        fprintf(stderr, "null metadata pointer did not fail closed\n");
        return 1;
    }
    memset(&meta, 0, sizeof(meta));
    if (srx_pqc_suite_metadata(&meta) != 1u ||
        meta.abi_version != 1u ||
        meta.client_share_bytes != 1216u ||
        meta.server_share_bytes != 1120u ||
        meta.xwing_label_len != 6u ||
        memcmp(meta.xwing_label, expected_label, SRX_XWING_LABEL_LEN) != 0) {
        fprintf(stderr, "suite metadata mismatch\n");
        return 1;
    }

    srx_pqc_zeroize(NULL, 16u);
    memset(secret, 0xA5, sizeof(secret));
    srx_pqc_zeroize(secret, sizeof(secret));
    for (i = 0u; i < sizeof(secret); ++i) {
        if (secret[i] != 0u) {
            fprintf(stderr, "zeroize left non-zero byte at %lu\n", (unsigned long)i);
            return 1;
        }
    }

    memset(a, 0x42, sizeof(a));
    memset(b, 0x42, sizeof(b));
    if (srx_pqc_ct_eq(a, b, sizeof(a)) != 1u) {
        fprintf(stderr, "ct_eq rejected equal buffers\n");
        return 1;
    }
    b[31] = 0x43u;
    if (srx_pqc_ct_eq(a, b, sizeof(a)) != 0u) {
        fprintf(stderr, "ct_eq accepted unequal buffers\n");
        return 1;
    }
    if (srx_pqc_ct_eq(NULL, b, sizeof(a)) != 0u || srx_pqc_ct_eq(a, NULL, sizeof(a)) != 0u) {
        fprintf(stderr, "ct_eq accepted null pointer\n");
        return 1;
    }

    {
        uint8_t seed64[SRX_MLKEM768_KEYGEN_SEED_BYTES];
        uint8_t seed32[SRX_MLKEM768_ENCAP_SEED_BYTES];
        uint8_t ek[SRX_MLKEM768_EK_BYTES];
        uint8_t dk[SRX_MLKEM768_DK_BYTES];
        uint8_t ct[SRX_MLKEM768_CT_BYTES];
        uint8_t ss_enc[SRX_MLKEM768_SS_BYTES];
        uint8_t ss_dec[SRX_MLKEM768_SS_BYTES];
        uint8_t ss_bad[SRX_MLKEM768_SS_BYTES];
        uint8_t bad_ek[SRX_MLKEM768_EK_BYTES];

        memset(seed64, 0x11, sizeof(seed64));
        memset(seed32, 0x22, sizeof(seed32));
        memset(bad_ek, 0xFF, sizeof(bad_ek));

        if (srx_pqc_mlkem768_keypair(seed64, ek, dk) != 1u) {
            fprintf(stderr, "mlkem768 keypair failed\n");
            return 1;
        }
        if (srx_pqc_mlkem768_encapsulate(bad_ek, seed32, ct, ss_enc) != 0u) {
            fprintf(stderr, "mlkem768 accepted invalid public key\n");
            return 1;
        }
        if (srx_pqc_mlkem768_encapsulate(ek, seed32, ct, ss_enc) != 1u) {
            fprintf(stderr, "mlkem768 encapsulate failed\n");
            return 1;
        }
        if (srx_pqc_mlkem768_decapsulate(dk, ct, ss_dec) != 1u) {
            fprintf(stderr, "mlkem768 decapsulate failed\n");
            return 1;
        }
        if (srx_pqc_ct_eq(ss_enc, ss_dec, SRX_MLKEM768_SS_BYTES) != 1u) {
            fprintf(stderr, "mlkem768 shared secret mismatch\n");
            return 1;
        }
        ct[0] ^= 0x01u;
        if (srx_pqc_mlkem768_decapsulate(dk, ct, ss_bad) != 1u ||
            srx_pqc_ct_eq(ss_enc, ss_bad, SRX_MLKEM768_SS_BYTES) != 0u) {
            fprintf(stderr, "mlkem768 implicit rejection failed\n");
            return 1;
        }
        srx_pqc_zeroize(dk, sizeof(dk));
        srx_pqc_zeroize(ss_enc, sizeof(ss_enc));
        srx_pqc_zeroize(ss_dec, sizeof(ss_dec));
        srx_pqc_zeroize(ss_bad, sizeof(ss_bad));
    }

    printf("srx_pqc_sys c_abi_harness ok\n");
    return 0;
}
