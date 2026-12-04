---
title: "init(compactRepresentable:)"
path: /documentation/cryptokit/p256/keyagreement/privatekey/init(compactrepresentable:)
url: https://developer.apple.com/documentation/cryptokit/p256/keyagreement/privatekey/init(compactrepresentable:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(compactRepresentable:)

*Initializer*

Creates a random P-256 private key for key agreement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(compactRepresentable: Bool = true)
```

## Parameters

- `compactRepresentable`: A Boolean value that indicates whether CryptoKit creates the key with the structure to enable compact point encoding.

## Discussion

Keys that use a compact point encoding enable shorter public keys, but aren’t compliant with FIPS certification. If your app requires FIPS certification, create a key with [`init(rawRepresentation:)`](init(rawrepresentation_)~0b0b8d.md).

## See Also

### Creating a private key

- [`init(rawRepresentation:)`](init(rawrepresentation_)~0b0b8d.md) — Creates a P-256 private key for key agreement from a collection of bytes.
- [`init(derRepresentation:)`](init(derrepresentation_)~95255a.md) — Creates a P-256 private key for key agreement from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(pemRepresentation:)`](init(pemrepresentation_)~70c0d2.md) — Creates a P-256 private key for key agreement from a Privacy-Enhanced Mail PEM) representation.
- [`init(x963Representation:)`](init(x963representation_)~5b74aa.md) — Creates a P-256 private key for key agreement from an ANSI x9.63 representation.
