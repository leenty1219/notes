---
title: "lockDSFID(requestFlags:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/lockdsfid(requestflags:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/lockdsfid(requestflags:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# lockDSFID(requestFlags:completionHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
func lockDSFID(requestFlags flags: NFCISO15693RequestFlag, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func lockDSFID(requestFlags flags: NFCISO15693RequestFlag) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*
