---
title: "CSSM_TP_PassThrough"
path: /documentation/security/cssm_tp_passthrough
url: https://developer.apple.com/documentation/security/cssm_tp_passthrough
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_TP_PassThrough

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_TP_PassThrough(CSSM_TP_HANDLE TPHandle, CSSM_CL_HANDLE CLHandle, CSSM_CC_HANDLE CCHandle, const CSSM_DL_DB_LIST *DBList, uint32 PassThroughId, const void *InputParams, void **OutputParams);
```
