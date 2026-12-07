---
title: "CSSM_CL_CrlGetFirstCachedFieldValue"
path: /documentation/security/cssm_cl_crlgetfirstcachedfieldvalue
url: https://developer.apple.com/documentation/security/cssm_cl_crlgetfirstcachedfieldvalue
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CrlGetFirstCachedFieldValue

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CrlGetFirstCachedFieldValue(CSSM_CL_HANDLE CLHandle, CSSM_HANDLE CrlHandle, const SecAsn1Item *CrlRecordIndex, const SecAsn1Oid *CrlField, CSSM_HANDLE_PTR ResultsHandle, uint32 *NumberOfMatchedFields, CSSM_DATA_PTR*Value);
```
