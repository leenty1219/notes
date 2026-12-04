---
title: "sendFeliCaCommand(commandPacket:completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/sendfelicacommand(commandpacket:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/sendfelicacommand(commandpacket:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# sendFeliCaCommand(commandPacket:completionHandler:)

*Instance Method*

Sends the FeliCa command packet data to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func sendFeliCaCommand(commandPacket: Data, completionHandler: @escaping @Sendable (Data, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func sendFeliCaCommand(commandPacket: Data) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst*
