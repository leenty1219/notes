---
title: "getSystemInfo(requestFlags:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/getsysteminfo(requestflags:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/getsysteminfo(requestflags:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)"
---

# getSystemInfo(requestFlags:completionHandler:)

*Instance Method*

Sends the Get System Information command (0x2B command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)

```swift
func getSystemInfo(requestFlags flags: NFCISO15693RequestFlag, completionHandler: @escaping (Int, Int, Int, Int, Int, (any Error)?) -> Void)
```
