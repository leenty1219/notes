---
title: "sendMiFareISO7816Command(_:resultHandler:)"
path: /documentation/corenfc/nfcmifaretag/sendmifareiso7816command(_:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfcmifaretag/sendmifareiso7816command(_:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# sendMiFareISO7816Command(_:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func sendMiFareISO7816Command(_ apdu: NFCISO7816APDU, resultHandler: @escaping @Sendable (Result<NFCISO7816ResponseAPDU, any Error>) -> Void)
```
