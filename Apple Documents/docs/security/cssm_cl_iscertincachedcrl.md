---
title: "CSSM_CL_IsCertInCachedCrl"
path: /documentation/security/cssm_cl_iscertincachedcrl
url: https://developer.apple.com/documentation/security/cssm_cl_iscertincachedcrl
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_IsCertInCachedCrl

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_IsCertInCachedCrl(CSSM_CL_HANDLE CLHandle, const SecAsn1Item *Cert, CSSM_HANDLE CrlHandle, CSSM_BOOL *CertFound, CSSM_DATA_PTR CrlRecordIndex);
```
