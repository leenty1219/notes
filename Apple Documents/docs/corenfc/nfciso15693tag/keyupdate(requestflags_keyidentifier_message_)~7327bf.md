---
title: "keyUpdate(requestFlags:keyIdentifier:message:)"
path: /documentation/corenfc/nfciso15693tag/keyupdate(requestflags:keyidentifier:message:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/keyupdate(requestflags:keyidentifier:message:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# keyUpdate(requestFlags:keyIdentifier:message:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
func keyUpdate(requestFlags flags: NFCISO15693RequestFlag, keyIdentifier: Int, message: Data) async throws -> (NFCISO15693ResponseFlag, Data)
```
