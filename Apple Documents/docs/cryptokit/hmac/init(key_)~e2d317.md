---
title: "init(key:)"
path: /documentation/cryptokit/hmac/init(key:)
url: https://developer.apple.com/documentation/cryptokit/hmac/init(key:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(key:)

*Initializer*

Creates a message authentication code generator.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(key: SymmetricKey)
```

## Parameters

- `key`: The symmetric key used to secure the computation.

## See Also

### Creating an authentication code iteratively

- [`update(data:)`](update(data_)~b24748.md) — Updates the message authentication code computation with a block of data.
- [`finalize()`](finalize().md) — Finalizes the message authentication computation and returns the computed code.
