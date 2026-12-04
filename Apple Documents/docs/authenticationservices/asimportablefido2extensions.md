---
title: "ASImportableFIDO2Extensions"
path: /documentation/authenticationservices/asimportablefido2extensions
url: https://developer.apple.com/documentation/authenticationservices/asimportablefido2extensions
kind: struct
module: Authentication Services
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# ASImportableFIDO2Extensions

*Structure*

A representation of FIDO2 extensions as defined in CXF.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
struct ASImportableFIDO2Extensions
```

## Topics

### Initializers

- [`init(hmacCredentials:largeBlob:)`](asimportablefido2extensions/init(hmaccredentials_largeblob_)~e029eb.md)

### Instance Properties

- [`hmacCredentials`](asimportablefido2extensions/hmaccredentials.md) — PRF extension.
- [`largeBlob`](asimportablefido2extensions/largeblob.md) — Large blob extension.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
