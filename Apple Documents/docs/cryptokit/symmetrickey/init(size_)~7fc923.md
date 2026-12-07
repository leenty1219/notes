---
title: "init(size:)"
path: /documentation/cryptokit/symmetrickey/init(size:)
url: https://developer.apple.com/documentation/cryptokit/symmetrickey/init(size:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(size:)

*Initializer*

Generates a new random key of the given size.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(size: SymmetricKeySize)
```

## Parameters

- `size`: The size of the key to generate. You can use one of the standard sizes, like [`bits256`](../symmetrickeysize/bits256.md), or you can create a key of custom length by initializing a [`SymmetricKeySize`](../symmetrickeysize.md) instance with a non-standard value.

## See Also

### Creating a key

- [`init(data:)`](init(data_)~bd64cf.md) — Creates a key from the given data.
