---
title: "CertRevoke"
path: /documentation/security/cssm_spi_tp_funcs-c.struct/certrevoke
url: https://developer.apple.com/documentation/security/cssm_spi_tp_funcs-c.struct/certrevoke
kind: property
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CertRevoke

*Instance Property*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
int (*)(long, long, long, const struct cssm_data *, const struct cssm_certgroup *, const struct cssm_certgroup *, const struct cssm_tp_verify_context *, struct cssm_tp_verify_context_result *, unsigned int, struct cssm_data *) CertRevoke;
```
