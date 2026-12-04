---
title: "init(x963Representation:)"
path: /documentation/cryptokit/p256/keyagreement/privatekey/init(x963representation:)
url: https://developer.apple.com/documentation/cryptokit/p256/keyagreement/privatekey/init(x963representation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(x963Representation:)

*Initializer*

Creates a P-256 private key for key agreement from an ANSI x9.63 representation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<Bytes>(x963Representation: Bytes) throws where Bytes : ContiguousBytes
```

## Parameters

- `x963Representation`: An ANSI x9.63 representation of the key.

## See Also

### Creating a private key

- [`init(rawRepresentation:)`](init(rawrepresentation_)~0b0b8d.md) — Creates a P-256 private key for key agreement from a collection of bytes.
- [`init(compactRepresentable:)`](init(compactrepresentable_)~930ecc.md) — Creates a random P-256 private key for key agreement.
- [`init(derRepresentation:)`](init(derrepresentation_)~95255a.md) — Creates a P-256 private key for key agreement from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(pemRepresentation:)`](init(pemrepresentation_)~70c0d2.md) — Creates a P-256 private key for key agreement from a Privacy-Enhanced Mail PEM) representation.
