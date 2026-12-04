---
title: "CrlVerify"
path: /documentation/security/cssm_spi_tp_funcs-c.struct/crlverify
url: https://developer.apple.com/documentation/security/cssm_spi_tp_funcs-c.struct/crlverify
kind: property
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CrlVerify

*Instance Property*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
int (*)(long, long, long, const struct cssm_encoded_crl *, const struct cssm_certgroup *, const struct cssm_tp_verify_context *, struct cssm_tp_verify_context_result *) CrlVerify;
```
