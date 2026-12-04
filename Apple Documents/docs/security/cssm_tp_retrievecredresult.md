---
title: "CSSM_TP_RetrieveCredResult"
path: /documentation/security/cssm_tp_retrievecredresult
url: https://developer.apple.com/documentation/security/cssm_tp_retrievecredresult
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_TP_RetrieveCredResult

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_TP_RetrieveCredResult(CSSM_TP_HANDLE TPHandle, const SecAsn1Item *ReferenceIdentifier, const CSSM_TP_CALLERAUTH_CONTEXT *CallerAuthCredentials, sint32 *EstimatedTime, CSSM_BOOL *ConfirmationRequired, CSSM_TP_RESULT_SET_PTR*RetrieveOutput);
```
