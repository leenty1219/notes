---
title: "GetDbAcl"
path: /documentation/security/cssm_spi_dl_funcs-c.struct/getdbacl
url: https://developer.apple.com/documentation/security/cssm_spi_dl_funcs-c.struct/getdbacl
kind: property
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# GetDbAcl

*Instance Property*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
int (*)(struct cssm_dl_db_handle, const char (*)[68], unsigned int *, struct cssm_acl_entry_info **) GetDbAcl;
```
