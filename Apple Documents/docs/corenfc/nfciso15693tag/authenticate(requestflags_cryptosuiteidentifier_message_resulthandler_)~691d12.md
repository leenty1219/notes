---
title: "authenticate(requestFlags:cryptoSuiteIdentifier:message:resultHandler:)"
path: /documentation/corenfc/nfciso15693tag/authenticate(requestflags:cryptosuiteidentifier:message:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/authenticate(requestflags:cryptosuiteidentifier:message:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# authenticate(requestFlags:cryptoSuiteIdentifier:message:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func authenticate(requestFlags flags: NFCISO15693RequestFlag, cryptoSuiteIdentifier: Int, message: Data, resultHandler: @escaping @Sendable (Result<(NFCISO15693ResponseFlag, Data), any Error>) -> Void)
```
