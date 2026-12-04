---
title: "CSSM_CSP_GetLoginAcl"
path: /documentation/security/cssm_csp_getloginacl
url: https://developer.apple.com/documentation/security/cssm_csp_getloginacl
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CSP_GetLoginAcl

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_CSP_GetLoginAcl(CSSM_CSP_HANDLE CSPHandle, const CSSM_STRING *SelectionTag, uint32 *NumberOfAclInfos, CSSM_ACL_ENTRY_INFO_PTR*AclInfos);
```
