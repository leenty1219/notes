---
title: "update(data:)"
path: /documentation/cryptokit/hmac/update(data:)
url: https://developer.apple.com/documentation/cryptokit/hmac/update(data:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# update(data:)

*Instance Method*

Updates the message authentication code computation with a block of data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
mutating func update<D>(data: D) where D : DataProtocol
```

## Parameters

- `data`: The data for which to compute the authentication code.

## See Also

### Creating an authentication code iteratively

- [`init(key:)`](init(key_)~e2d317.md) — Creates a message authentication code generator.
- [`finalize()`](finalize().md) — Finalizes the message authentication computation and returns the computed code.
