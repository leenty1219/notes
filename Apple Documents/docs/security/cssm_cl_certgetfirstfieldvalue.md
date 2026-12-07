---
title: "CSSM_CL_CertGetFirstFieldValue"
path: /documentation/security/cssm_cl_certgetfirstfieldvalue
url: https://developer.apple.com/documentation/security/cssm_cl_certgetfirstfieldvalue
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CertGetFirstFieldValue

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CertGetFirstFieldValue(CSSM_CL_HANDLE CLHandle, const SecAsn1Item *Cert, const SecAsn1Oid *CertField, CSSM_HANDLE_PTR ResultsHandle, uint32 *NumberOfMatchedFields, CSSM_DATA_PTR*Value);
```
