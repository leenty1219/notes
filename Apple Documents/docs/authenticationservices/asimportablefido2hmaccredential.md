---
title: "ASImportableFIDO2HMACCredential"
path: /documentation/authenticationservices/asimportablefido2hmaccredential
url: https://developer.apple.com/documentation/authenticationservices/asimportablefido2hmaccredential
kind: struct
module: Authentication Services
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# ASImportableFIDO2HMACCredential

*Structure*

A representation of FIDO2 HMAC Credentials as defined in CXF.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
struct ASImportableFIDO2HMACCredential
```

## Topics

### Initializers

- [`init(algorithm:credentialWithUV:credentialWithoutUV:)`](asimportablefido2hmaccredential/init(algorithm_credentialwithuv_credentialwithoutuv_)~847b0f.md)

### Instance Properties

- [`algorithm`](asimportablefido2hmaccredential/algorithm-swift.property.md) — Algorithm used to generate the shared secret from the credentials.
- [`credentialWithUV`](asimportablefido2hmaccredential/credentialwithuv.md) — Credential to use when user verification is performed.
- [`credentialWithoutUV`](asimportablefido2hmaccredential/credentialwithoutuv.md) — Credential to use when user verification is not performed.

### Enumerations

- [`ASImportableFIDO2HMACCredential.Algorithm`](asimportablefido2hmaccredential/algorithm-swift.enum.md)

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
