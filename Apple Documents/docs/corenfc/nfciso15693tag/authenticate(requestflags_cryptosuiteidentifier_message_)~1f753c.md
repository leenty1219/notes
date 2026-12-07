---
title: "authenticate(requestFlags:cryptoSuiteIdentifier:message:)"
path: /documentation/corenfc/nfciso15693tag/authenticate(requestflags:cryptosuiteidentifier:message:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/authenticate(requestflags:cryptosuiteidentifier:message:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# authenticate(requestFlags:cryptoSuiteIdentifier:message:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
func authenticate(requestFlags flags: NFCISO15693RequestFlag, cryptoSuiteIdentifier: Int, message: Data) async throws -> (NFCISO15693ResponseFlag, Data)
```
