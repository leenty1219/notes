---
title: "generate()"
path: /documentation/cryptokit/mlkem1024/privatekey/generate()
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/privatekey/generate()
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# generate()

*Type Method*

Generates a new, random private key.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func generate() throws -> MLKEM1024.PrivateKey
```

## See Also

### Creating a private key

- [`init()`](init().md) — Initializes a random private key.
- [`init(integrityCheckedRepresentation:)`](init(integritycheckedrepresentation_)~4567bb.md) — Initializes a private key from an integrity-checked representation.
- [`init(seedRepresentation:publicKey:)`](init(seedrepresentation_publickey_)~3b5b11.md) — Initializes a private key from a seed representation and optional public key.
