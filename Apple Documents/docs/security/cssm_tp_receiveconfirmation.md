---
title: "CSSM_TP_ReceiveConfirmation"
path: /documentation/security/cssm_tp_receiveconfirmation
url: https://developer.apple.com/documentation/security/cssm_tp_receiveconfirmation
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_TP_ReceiveConfirmation

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_TP_ReceiveConfirmation(CSSM_TP_HANDLE TPHandle, const SecAsn1Item *ReferenceIdentifier, CSSM_TP_CONFIRM_RESPONSE_PTR*Responses, sint32 *ElapsedTime);
```
