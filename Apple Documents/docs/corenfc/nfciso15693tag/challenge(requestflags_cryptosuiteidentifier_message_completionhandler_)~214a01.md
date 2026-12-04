---
title: "challenge(requestFlags:cryptoSuiteIdentifier:message:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/challenge(requestflags:cryptosuiteidentifier:message:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/challenge(requestflags:cryptosuiteidentifier:message:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# challenge(requestFlags:cryptoSuiteIdentifier:message:completionHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func challenge(requestFlags flags: NFCISO15693RequestFlag, cryptoSuiteIdentifier: Int, message: Data, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
