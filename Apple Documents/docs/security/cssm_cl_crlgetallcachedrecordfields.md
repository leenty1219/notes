---
title: "CSSM_CL_CrlGetAllCachedRecordFields"
path: /documentation/security/cssm_cl_crlgetallcachedrecordfields
url: https://developer.apple.com/documentation/security/cssm_cl_crlgetallcachedrecordfields
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CrlGetAllCachedRecordFields

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CrlGetAllCachedRecordFields(CSSM_CL_HANDLE CLHandle, CSSM_HANDLE CrlHandle, const SecAsn1Item *CrlRecordIndex, uint32 *NumberOfFields, CSSM_FIELD_PTR*CrlFields);
```
