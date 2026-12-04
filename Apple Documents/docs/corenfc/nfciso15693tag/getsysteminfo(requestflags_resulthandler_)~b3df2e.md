---
title: "getSystemInfo(requestFlags:resultHandler:)"
path: /documentation/corenfc/nfciso15693tag/getsysteminfo(requestflags:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/getsysteminfo(requestflags:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# getSystemInfo(requestFlags:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func getSystemInfo(requestFlags flags: NFCISO15693RequestFlag, resultHandler: @escaping @Sendable (Result<NFCISO15693SystemInfo, any Error>) -> Void)
```
