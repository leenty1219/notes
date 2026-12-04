---
title: "resetMode(completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/resetmode(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/resetmode(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# resetMode(completionHandler:)

*Instance Method*

Sends the Reset Mode command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func resetMode(completionHandler: @escaping @Sendable (Int, Int, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func resetMode() async throws -> (Int, Int)
```
*Platforms: iOS, iPadOS, Mac Catalyst*
