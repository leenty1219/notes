---
title: "requestSpecificationVersion(completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/requestspecificationversion(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/requestspecificationversion(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# requestSpecificationVersion(completionHandler:)

*Instance Method*

Sends the Request Specification Version command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func requestSpecificationVersion(completionHandler: @escaping @Sendable (Int, Int, Data, Data, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func requestSpecificationVersion() async throws -> (Int, Int, Data, Data)
```
*Platforms: iOS, iPadOS, Mac Catalyst*
