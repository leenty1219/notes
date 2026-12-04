---
title: "init(integrityCheckedRepresentation:)"
path: /documentation/cryptokit/mlkem1024/privatekey/init(integritycheckedrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/privatekey/init(integritycheckedrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(integrityCheckedRepresentation:)

*Initializer*

Initializes a private key from an integrity-checked representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<D>(integrityCheckedRepresentation: D) throws where D : DataProtocol
```

## Parameters

- `integrityCheckedRepresentation`: A representation of the private key that includes the seed value, and a hash of the corresponding public key.

## See Also

### Creating a private key

- [`generate()`](generate().md) — Generates a new, random private key.
- [`init()`](init().md) — Initializes a random private key.
- [`init(seedRepresentation:publicKey:)`](init(seedrepresentation_publickey_)~3b5b11.md) — Initializes a private key from a seed representation and optional public key.
