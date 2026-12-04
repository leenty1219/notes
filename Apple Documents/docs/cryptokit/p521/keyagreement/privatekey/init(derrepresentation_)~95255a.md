---
title: "init(derRepresentation:)"
path: /documentation/cryptokit/p521/keyagreement/privatekey/init(derrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/p521/keyagreement/privatekey/init(derrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(derRepresentation:)

*Initializer*

Creates a P-521 private key for key agreement from a Distinguished Encoding Rules (DER) encoded representation.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
init<Bytes>(derRepresentation: Bytes) throws where Bytes : RandomAccessCollection, Bytes.Element == UInt8
```

## Parameters

- `derRepresentation`: A DER-encoded representation of the key.

## See Also

### Creating a private key

- [`init(compactRepresentable:)`](init(compactrepresentable_)~930ecc.md) — Creates a random P-521 private key for key agreement.
- [`init(rawRepresentation:)`](init(rawrepresentation_)~0b0b8d.md) — Creates a P-521 private key for key agreement from a collection of bytes.
- [`init(pemRepresentation:)`](init(pemrepresentation_)~70c0d2.md) — Creates a P-521 private key for key agreement from a Privacy-Enhanced Mail PEM) representation.
- [`init(x963Representation:)`](init(x963representation_)~5b74aa.md) — Creates a P-521 private key for key agreement from an ANSI x9.63 representation.
