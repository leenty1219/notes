---
title: "init(seedRepresentation:publicKey:)"
path: /documentation/cryptokit/mlkem1024/privatekey/init(seedrepresentation:publickey:)
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/privatekey/init(seedrepresentation:publickey:)
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(seedRepresentation:publicKey:)

*Initializer*

Initializes a private key from a seed representation and optional public key.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<D>(seedRepresentation: D, publicKey: MLKEM1024.PublicKey?) throws where D : DataProtocol
```

## Parameters

- `seedRepresentation`: The seed representation `d||z`, as specified in the `ML-KEM.KeyGen_internal(d,z)` algorithm (Algorithm 16) of FIPS 203.
- `publicKey`: An optional public key. Pass this to check that the initialized private key is consistent with the public key. The initializer throws if the public key doesn’t match the expected value.

## See Also

### Creating a private key

- [`generate()`](generate().md) — Generates a new, random private key.
- [`init()`](init().md) — Initializes a random private key.
- [`init(integrityCheckedRepresentation:)`](init(integritycheckedrepresentation_)~4567bb.md) — Initializes a private key from an integrity-checked representation.
