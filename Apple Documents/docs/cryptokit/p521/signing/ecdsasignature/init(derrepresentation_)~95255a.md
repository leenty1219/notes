---
title: "init(derRepresentation:)"
path: /documentation/cryptokit/p521/signing/ecdsasignature/init(derrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/p521/signing/ecdsasignature/init(derrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(derRepresentation:)

*Initializer*

Creates a P-521 digital signature from a Distinguished Encoding Rules (DER) encoded representation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(derRepresentation: D) throws where D : DataProtocol
```

## Parameters

- `derRepresentation`: The DER-encoded representation of the signature.

## See Also

### Creating a signature

- [`init(rawRepresentation:)`](init(rawrepresentation_)~0b0b8d.md) — Creates a P-521 digital signature from a raw representation.
