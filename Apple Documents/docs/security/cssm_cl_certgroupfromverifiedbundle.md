---
title: "CSSM_CL_CertGroupFromVerifiedBundle"
path: /documentation/security/cssm_cl_certgroupfromverifiedbundle
url: https://developer.apple.com/documentation/security/cssm_cl_certgroupfromverifiedbundle
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CertGroupFromVerifiedBundle

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CertGroupFromVerifiedBundle(CSSM_CL_HANDLE CLHandle, CSSM_CC_HANDLE CCHandle, const CSSM_CERT_BUNDLE *CertBundle, const SecAsn1Item *SignerCert, CSSM_CERTGROUP_PTR*CertGroup);
```
