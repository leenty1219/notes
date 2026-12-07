---
title: "init(data:)"
path: /documentation/cryptokit/symmetrickey/init(data:)
url: https://developer.apple.com/documentation/cryptokit/symmetrickey/init(data:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(data:)

*Initializer*

Creates a key from the given data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(data: D) where D : ContiguousBytes
```

## Parameters

- `data`: The contiguous bytes from which to create the key.

## See Also

### Creating a key

- [`init(size:)`](init(size_)~7fc923.md) — Generates a new random key of the given size.
