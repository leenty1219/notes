---
title: "init(rawRepresentation:)"
path: /documentation/cryptokit/p521/signing/ecdsasignature/init(rawrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/p521/signing/ecdsasignature/init(rawrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(rawRepresentation:)

*Initializer*

Creates a P-521 digital signature from a raw representation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(rawRepresentation: D) throws where D : DataProtocol
```

## Parameters

- `rawRepresentation`: A raw representation of the signature as a collection of contiguous bytes.

## See Also

### Creating a signature

- [`init(derRepresentation:)`](init(derrepresentation_)~95255a.md) — Creates a P-521 digital signature from a Distinguished Encoding Rules (DER) encoded representation.
