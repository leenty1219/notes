---
title: "CSSM_DecryptDataUpdate"
path: /documentation/security/cssm_decryptdataupdate
url: https://developer.apple.com/documentation/security/cssm_decryptdataupdate
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_DecryptDataUpdate

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_DecryptDataUpdate(CSSM_CC_HANDLE CCHandle, const SecAsn1Item *CipherBufs, uint32 CipherBufCount, CSSM_DATA_PTR ClearBufs, uint32 ClearBufCount, CSSM_SIZE *bytesDecrypted);
```
