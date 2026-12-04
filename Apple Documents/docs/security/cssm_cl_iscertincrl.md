---
title: "CSSM_CL_IsCertInCrl"
path: /documentation/security/cssm_cl_iscertincrl
url: https://developer.apple.com/documentation/security/cssm_cl_iscertincrl
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_IsCertInCrl

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_IsCertInCrl(CSSM_CL_HANDLE CLHandle, const SecAsn1Item *Cert, const SecAsn1Item *Crl, CSSM_BOOL *CertFound);
```
