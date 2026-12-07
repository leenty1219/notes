---
title: "CSSM_CSP_CreateAsymmetricContext"
path: /documentation/security/cssm_csp_createasymmetriccontext
url: https://developer.apple.com/documentation/security/cssm_csp_createasymmetriccontext
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CSP_CreateAsymmetricContext

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CSP_CreateAsymmetricContext(CSSM_CSP_HANDLE CSPHandle, CSSM_ALGORITHMS AlgorithmID, const CSSM_ACCESS_CREDENTIALS *AccessCred, const CSSM_KEY *Key, CSSM_PADDING Padding, CSSM_CC_HANDLE *NewContextHandle);
```
