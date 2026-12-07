---
title: "init(pemRepresentation:)"
path: /documentation/cryptokit/p256/keyagreement/privatekey/init(pemrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/p256/keyagreement/privatekey/init(pemrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(pemRepresentation:)

*Initializer*

Creates a P-256 private key for key agreement from a Privacy-Enhanced Mail PEM) representation.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
init(pemRepresentation: String) throws
```

## Parameters

- `pemRepresentation`: A PEM representation of the key.

## See Also

### Creating a private key

- [`init(rawRepresentation:)`](init(rawrepresentation_)~0b0b8d.md) — Creates a P-256 private key for key agreement from a collection of bytes.
- [`init(compactRepresentable:)`](init(compactrepresentable_)~930ecc.md) — Creates a random P-256 private key for key agreement.
- [`init(derRepresentation:)`](init(derrepresentation_)~95255a.md) — Creates a P-256 private key for key agreement from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(x963Representation:)`](init(x963representation_)~5b74aa.md) — Creates a P-256 private key for key agreement from an ANSI x9.63 representation.
