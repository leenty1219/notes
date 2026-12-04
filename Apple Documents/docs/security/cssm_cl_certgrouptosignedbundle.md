---
title: "CSSM_CL_CertGroupToSignedBundle"
path: /documentation/security/cssm_cl_certgrouptosignedbundle
url: https://developer.apple.com/documentation/security/cssm_cl_certgrouptosignedbundle
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CL_CertGroupToSignedBundle

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CL_CertGroupToSignedBundle(CSSM_CL_HANDLE CLHandle, CSSM_CC_HANDLE CCHandle, const CSSM_CERTGROUP *CertGroupToBundle, const CSSM_CERT_BUNDLE_HEADER *BundleInfo, CSSM_DATA_PTR SignedBundle);
```
