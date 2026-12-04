---
title: "CSSM_CSP_CreateSignatureContext"
path: /documentation/security/cssm_csp_createsignaturecontext
url: https://developer.apple.com/documentation/security/cssm_csp_createsignaturecontext
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CSP_CreateSignatureContext

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CSP_CreateSignatureContext(CSSM_CSP_HANDLE CSPHandle, CSSM_ALGORITHMS AlgorithmID, const CSSM_ACCESS_CREDENTIALS *AccessCred, const CSSM_KEY *Key, CSSM_CC_HANDLE *NewContextHandle);
```
