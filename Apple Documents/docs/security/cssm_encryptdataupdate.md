---
title: "CSSM_EncryptDataUpdate"
path: /documentation/security/cssm_encryptdataupdate
url: https://developer.apple.com/documentation/security/cssm_encryptdataupdate
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_EncryptDataUpdate

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_EncryptDataUpdate(CSSM_CC_HANDLE CCHandle, const SecAsn1Item *ClearBufs, uint32 ClearBufCount, CSSM_DATA_PTR CipherBufs, uint32 CipherBufCount, CSSM_SIZE *bytesEncrypted);
```
