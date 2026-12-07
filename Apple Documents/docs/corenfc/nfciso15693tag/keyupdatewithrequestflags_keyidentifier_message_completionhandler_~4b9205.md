---
title: "keyUpdateWithRequestFlags:keyIdentifier:message:completionHandler:"
path: /documentation/corenfc/nfciso15693tag/keyupdatewithrequestflags:keyidentifier:message:completionhandler:
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/keyupdatewithrequestflags:keyidentifier:message:completionhandler:
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# keyUpdateWithRequestFlags:keyIdentifier:message:completionHandler:

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```occ
- (void) keyUpdateWithRequestFlags:(NFCISO15693RequestFlag) flags keyIdentifier:(NSInteger) keyIdentifier message:(NSData *) message completionHandler:(void (^)(NFCISO15693ResponseFlag responseFlag, NSData *response, NSError *error)) completionHandler;
```
