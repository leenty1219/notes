---
title: "CSSM_CL_CertGetFirstCachedFieldValue"
path: /documentation/security/cssm_cl_certgetfirstcachedfieldvalue
url: https://developer.apple.com/documentation/security/cssm_cl_certgetfirstcachedfieldvalue
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CertGetFirstCachedFieldValue

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CertGetFirstCachedFieldValue(CSSM_CL_HANDLE CLHandle, CSSM_HANDLE CertHandle, const SecAsn1Oid *CertField, CSSM_HANDLE_PTR ResultsHandle, uint32 *NumberOfMatchedFields, CSSM_DATA_PTR*Value);
```
