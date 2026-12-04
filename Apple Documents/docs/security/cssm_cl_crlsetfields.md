---
title: "CSSM_CL_CrlSetFields"
path: /documentation/security/cssm_cl_crlsetfields
url: https://developer.apple.com/documentation/security/cssm_cl_crlsetfields
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CrlSetFields

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CrlSetFields(CSSM_CL_HANDLE CLHandle, uint32 NumberOfFields, const CSSM_FIELD *CrlTemplate, const SecAsn1Item *OldCrl, CSSM_DATA_PTR ModifiedCrl);
```
