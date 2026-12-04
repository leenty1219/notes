---
title: "CSSM_ChangeKeyOwner"
path: /documentation/security/cssm_changekeyowner
url: https://developer.apple.com/documentation/security/cssm_changekeyowner
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_ChangeKeyOwner

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_ChangeKeyOwner(CSSM_CSP_HANDLE CSPHandle, const CSSM_ACCESS_CREDENTIALS *AccessCred, const CSSM_KEY *Key, const CSSM_ACL_OWNER_PROTOTYPE *NewOwner);
```
