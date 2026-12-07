---
title: "requestResponse(completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/requestresponse(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/requestresponse(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# requestResponse(completionHandler:)

*Instance Method*

Sends the Request Response command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func requestResponse(completionHandler: @escaping @Sendable (Int, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func requestResponse() async throws -> Int
```
*Platforms: iOS, iPadOS, Mac Catalyst*
