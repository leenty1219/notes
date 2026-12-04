---
title: "CSSM_TP_CertReclaimKey"
path: /documentation/security/cssm_tp_certreclaimkey
url: https://developer.apple.com/documentation/security/cssm_tp_certreclaimkey
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_TP_CertReclaimKey

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_TP_CertReclaimKey(CSSM_TP_HANDLE TPHandle, const CSSM_CERTGROUP *CertGroup, uint32 CertIndex, CSSM_LONG_HANDLE KeyCacheHandle, CSSM_CSP_HANDLE CSPHandle, const CSSM_RESOURCE_CONTROL_CONTEXT *CredAndAclEntry);
```
