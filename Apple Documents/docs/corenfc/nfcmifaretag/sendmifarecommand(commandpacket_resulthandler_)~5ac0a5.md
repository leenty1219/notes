---
title: "sendMiFareCommand(commandPacket:resultHandler:)"
path: /documentation/corenfc/nfcmifaretag/sendmifarecommand(commandpacket:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfcmifaretag/sendmifarecommand(commandpacket:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# sendMiFareCommand(commandPacket:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func sendMiFareCommand(commandPacket command: Data, resultHandler: @escaping @Sendable (Result<Data, any Error>) -> Void)
```
