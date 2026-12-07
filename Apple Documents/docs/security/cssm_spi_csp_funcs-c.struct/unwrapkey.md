---
title: "UnwrapKey"
path: /documentation/security/cssm_spi_csp_funcs-c.struct/unwrapkey
url: https://developer.apple.com/documentation/security/cssm_spi_csp_funcs-c.struct/unwrapkey
kind: property
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# UnwrapKey

*Instance Property*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
int (*)(long, unsigned long long, const struct cssm_context *, const struct cssm_key *, const struct cssm_key *, unsigned int, unsigned int, const struct cssm_data *, const struct cssm_resource_control_context *, struct cssm_key *, struct cssm_data *, unsigned long long) UnwrapKey;
```
