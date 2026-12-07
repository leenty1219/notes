---
title: "resetToReady(requestFlags:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/resettoready(requestflags:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/resettoready(requestflags:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# resetToReady(requestFlags:completionHandler:)

*Instance Method*

Sends the Reset To Ready command (0x26 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func resetToReady(requestFlags flags: NFCISO15693RequestFlag, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func resetToReady(requestFlags flags: NFCISO15693RequestFlag) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*
