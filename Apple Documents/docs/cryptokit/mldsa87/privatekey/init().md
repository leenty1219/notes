---
title: "init()"
path: /documentation/cryptokit/mldsa87/privatekey/init()
url: https://developer.apple.com/documentation/cryptokit/mldsa87/privatekey/init()
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init()

*Initializer*

Creates a random MLDSA87 private key.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init() throws
```

## Discussion

This initializer is marked `throws` to support use in generic contexts, but key generation itself doesn’t produce errors.

When you call this initializer directly on a concrete type, rather than through a generic type parameter, you can safely call `try!` to create the key:

```swift
let privateKey = try! MLDSA87.PrivateKey()
```

## See Also

### Creating a private key

- [`init(integrityCheckedRepresentation:)`](init(integritycheckedrepresentation_)~4567bb.md) — Initializes a private key from an integrity-checked data representation.
- [`init(seedRepresentation:publicKey:)`](init(seedrepresentation_publickey_)~3b5b11.md) — Initializes a private key from the seed representation.
