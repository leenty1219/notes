---
title: "init(integrityCheckedRepresentation:)"
path: /documentation/cryptokit/mldsa87/privatekey/init(integritycheckedrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/mldsa87/privatekey/init(integritycheckedrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(integrityCheckedRepresentation:)

*Initializer*

Initializes a private key from an integrity-checked data representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<D>(integrityCheckedRepresentation: D) throws where D : DataProtocol
```

## Parameters

- `integrityCheckedRepresentation`: The integrity-checked data representation of the private key. The parameter needs to be 64 bytes long, and contain the seed and a hash of the public key.

## See Also

### Creating a private key

- [`init()`](init().md) — Creates a random MLDSA87 private key.
- [`init(seedRepresentation:publicKey:)`](init(seedrepresentation_publickey_)~3b5b11.md) — Initializes a private key from the seed representation.
