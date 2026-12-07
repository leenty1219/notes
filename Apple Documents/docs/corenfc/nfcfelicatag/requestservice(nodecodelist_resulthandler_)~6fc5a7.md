---
title: "requestService(nodeCodeList:resultHandler:)"
path: /documentation/corenfc/nfcfelicatag/requestservice(nodecodelist:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/requestservice(nodecodelist:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# requestService(nodeCodeList:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func requestService(nodeCodeList: [Data], resultHandler: @escaping @Sendable (Result<[Data], any Error>) -> Void)
```
