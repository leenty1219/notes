---
title: "init(rawRepresentation:)"
path: /documentation/cryptokit/curve25519/signing/privatekey/init(rawrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/curve25519/signing/privatekey/init(rawrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(rawRepresentation:)

*Initializer*

Creates a Curve25519 private key for signing from a data representation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(rawRepresentation data: D) throws where D : ContiguousBytes
```

## Parameters

- `data`: A representation of the key as contiguous bytes from which to create the key.

## See Also

### Creating a private key

- [`init()`](init().md) — Creates a random Curve25519 private key for signing.
