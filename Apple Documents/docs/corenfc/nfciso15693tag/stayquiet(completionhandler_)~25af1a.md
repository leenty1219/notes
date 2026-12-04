---
title: "stayQuiet(completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/stayquiet(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/stayquiet(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# stayQuiet(completionHandler:)

*Instance Method*

Sends a Stay Quiet command (0x02 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func stayQuiet(completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func stayQuiet() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*
