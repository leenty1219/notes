---
title: "CSSM_VerifyData"
path: /documentation/security/cssm_verifydata
url: https://developer.apple.com/documentation/security/cssm_verifydata
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_VerifyData

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_VerifyData(CSSM_CC_HANDLE CCHandle, const SecAsn1Item *DataBufs, uint32 DataBufCount, CSSM_ALGORITHMS DigestAlgorithm, const SecAsn1Item *Signature);
```
