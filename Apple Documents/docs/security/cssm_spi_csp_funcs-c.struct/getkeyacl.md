---
title: "GetKeyAcl"
path: /documentation/security/cssm_spi_csp_funcs-c.struct/getkeyacl
url: https://developer.apple.com/documentation/security/cssm_spi_csp_funcs-c.struct/getkeyacl
kind: property
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# GetKeyAcl

*Instance Property*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
int (*)(long, const struct cssm_key *, const char (*)[68], unsigned int *, struct cssm_acl_entry_info **) GetKeyAcl;
```
