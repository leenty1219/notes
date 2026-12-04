---
title: "CSSM_CL_CrlSign"
path: /documentation/security/cssm_cl_crlsign
url: https://developer.apple.com/documentation/security/cssm_cl_crlsign
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CrlSign

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CrlSign(CSSM_CL_HANDLE CLHandle, CSSM_CC_HANDLE CCHandle, const SecAsn1Item *UnsignedCrl, const CSSM_FIELD *SignScope, uint32 ScopeSize, CSSM_DATA_PTR SignedCrl);
```
