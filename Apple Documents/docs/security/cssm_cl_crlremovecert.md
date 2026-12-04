---
title: "CSSM_CL_CrlRemoveCert"
path: /documentation/security/cssm_cl_crlremovecert
url: https://developer.apple.com/documentation/security/cssm_cl_crlremovecert
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CrlRemoveCert

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CrlRemoveCert(CSSM_CL_HANDLE CLHandle, const SecAsn1Item *Cert, const SecAsn1Item *OldCrl, CSSM_DATA_PTR NewCrl);
```
