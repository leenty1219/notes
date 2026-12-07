---
title: "init(rawRepresentation:)"
path: /documentation/cryptokit/p384/keyagreement/publickey/init(rawrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/p384/keyagreement/publickey/init(rawrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(rawRepresentation:)

*Initializer*

Creates a P-384 public key for key agreement from a collection of bytes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(rawRepresentation: D) throws where D : ContiguousBytes
```

## Parameters

- `rawRepresentation`: A raw representation of the key as a collection of contiguous bytes.

## See Also

### Creating a public key

- [`init(compactRepresentation:)`](init(compactrepresentation_)~2ed3c6.md) — Creates a P-384 public key for key agreement from a compact representation of the key.
- [`init(derRepresentation:)`](init(derrepresentation_)~95255a.md) — Creates a P-384 public key for key agreement from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(pemRepresentation:)`](init(pemrepresentation_)~70c0d2.md) — Creates a P-384 public key for key agreement from a Privacy-Enhanced Mail (PEM) representation.
- [`init(x963Representation:)`](init(x963representation_)~5b74aa.md) — Creates a P-384 public key for key agreement from an ANSI x9.63 representation.
- [`init(compressedRepresentation:)`](init(compressedrepresentation_)~3c9d88.md) — Creates a P-384 public key for key agreement from a compressed representation of the key.
