---
title: "init(rawRepresentation:)"
path: /documentation/cryptokit/curve25519/keyagreement/privatekey/init(rawrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/curve25519/keyagreement/privatekey/init(rawrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(rawRepresentation:)

*Initializer*

Creates a Curve25519 private key for key agreement from a collection of bytes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(rawRepresentation: D) throws where D : ContiguousBytes
```

## Parameters

- `rawRepresentation`: A raw representation of the key as a collection of contiguous bytes.

## See Also

### Creating a private key

- [`init()`](init().md) — Creates a random Curve25519 private key for key agreement.
