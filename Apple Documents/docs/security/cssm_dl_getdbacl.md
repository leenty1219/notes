---
title: "CSSM_DL_GetDbAcl"
path: /documentation/security/cssm_dl_getdbacl
url: https://developer.apple.com/documentation/security/cssm_dl_getdbacl
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_DL_GetDbAcl

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_DL_GetDbAcl(CSSM_DL_DB_HANDLE DLDBHandle, const CSSM_STRING *SelectionTag, uint32 *NumberOfAclInfos, CSSM_ACL_ENTRY_INFO_PTR*AclInfos);
```
