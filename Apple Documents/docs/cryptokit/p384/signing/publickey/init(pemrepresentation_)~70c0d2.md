---
title: "init(pemRepresentation:)"
path: /documentation/cryptokit/p384/signing/publickey/init(pemrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/p384/signing/publickey/init(pemrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(pemRepresentation:)

*Initializer*

Creates a P-384 public key for signing from a Privacy-Enhanced Mail (PEM) representation.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
init(pemRepresentation: String) throws
```

## Parameters

- `pemRepresentation`: A PEM representation of the key.

## See Also

### Creating a key

- [`init(rawRepresentation:)`](init(rawrepresentation_)~0b0b8d.md) — Creates a P-384 public key for signing from a collection of bytes.
- [`init(compactRepresentation:)`](init(compactrepresentation_)~2ed3c6.md) — Creates a P-384 public key for signing from a compact representation of the key.
- [`init(compressedRepresentation:)`](init(compressedrepresentation_)~3c9d88.md) — Creates a P-384 public key for signing from a compressed representation of the key.
- [`init(derRepresentation:)`](init(derrepresentation_)~95255a.md) — Creates a P-384 public key for signing from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(x963Representation:)`](init(x963representation_)~5b74aa.md) — Creates a P-384 public key for signing from an ANSI x9.63 representation.
