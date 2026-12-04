---
title: "sendRequestWithFlag:commandCode:data:completionHandler:"
path: /documentation/corenfc/nfciso15693tag/sendrequestwithflag:commandcode:data:completionhandler:
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/sendrequestwithflag:commandcode:data:completionhandler:
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# sendRequestWithFlag:commandCode:data:completionHandler:

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```occ
- (void) sendRequestWithFlag:(NSInteger) flags commandCode:(NSInteger) commandCode data:(NSData *) data completionHandler:(void (^)(NFCISO15693ResponseFlag responseFlag, NSData *data, NSError *error)) completionHandler;
```
