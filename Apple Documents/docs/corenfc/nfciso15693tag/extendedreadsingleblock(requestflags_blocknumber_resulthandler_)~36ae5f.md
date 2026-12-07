---
title: "extendedReadSingleBlock(requestFlags:blockNumber:resultHandler:)"
path: /documentation/corenfc/nfciso15693tag/extendedreadsingleblock(requestflags:blocknumber:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/extendedreadsingleblock(requestflags:blocknumber:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# extendedReadSingleBlock(requestFlags:blockNumber:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func extendedReadSingleBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: Int, resultHandler: @escaping @Sendable (Result<Data, any Error>) -> Void)
```
