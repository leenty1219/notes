---
title: "readBuffer(requestFlags:resultHandler:)"
path: /documentation/corenfc/nfciso15693tag/readbuffer(requestflags:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/readbuffer(requestflags:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# readBuffer(requestFlags:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func readBuffer(requestFlags flags: NFCISO15693RequestFlag, resultHandler: @escaping @Sendable (Result<(NFCISO15693ResponseFlag, Data), any Error>) -> Void)
```
