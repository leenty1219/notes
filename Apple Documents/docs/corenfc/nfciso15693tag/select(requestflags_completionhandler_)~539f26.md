---
title: "select(requestFlags:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/select(requestflags:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/select(requestflags:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# select(requestFlags:completionHandler:)

*Instance Method*

Sends the Select command (0x25 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func select(requestFlags flags: NFCISO15693RequestFlag, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func select(requestFlags flags: NFCISO15693RequestFlag) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*
