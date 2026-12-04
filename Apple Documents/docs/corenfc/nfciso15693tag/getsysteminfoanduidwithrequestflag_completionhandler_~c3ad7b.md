---
title: "getSystemInfoAndUIDWithRequestFlag:completionHandler:"
path: /documentation/corenfc/nfciso15693tag/getsysteminfoanduidwithrequestflag:completionhandler:
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/getsysteminfoanduidwithrequestflag:completionhandler:
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# getSystemInfoAndUIDWithRequestFlag:completionHandler:

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```occ
- (void) getSystemInfoAndUIDWithRequestFlag:(NFCISO15693RequestFlag) flags completionHandler:(void (^)(NSData *uid, NSInteger dsfid, NSInteger afi, NSInteger blockSize, NSInteger blockCount, NSInteger icReference, NSError *error)) completionHandler;
```
