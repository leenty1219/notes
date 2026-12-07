---
title: "requestSystemCode(completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/requestsystemcode(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/requestsystemcode(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# requestSystemCode(completionHandler:)

*Instance Method*

Sends the Request System Code command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func requestSystemCode(completionHandler: @escaping @Sendable ([Data], (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func requestSystemCode() async throws -> [Data]
```
*Platforms: iOS, iPadOS, Mac Catalyst*
