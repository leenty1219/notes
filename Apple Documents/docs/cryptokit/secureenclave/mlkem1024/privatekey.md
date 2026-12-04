---
title: "SecureEnclave.MLKEM1024.PrivateKey"
path: /documentation/cryptokit/secureenclave/mlkem1024/privatekey
url: https://developer.apple.com/documentation/cryptokit/secureenclave/mlkem1024/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# SecureEnclave.MLKEM1024.PrivateKey

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`generate()`](privatekey/generate().md) — Generates a new random private key.
- [`init(accessControl:authenticationContext:)`](privatekey/init(accesscontrol_authenticationcontext_)~a5b8d9.md)
- [`init(dataRepresentation:authenticationContext:)`](privatekey/init(datarepresentation_authenticationcontext_)~c0e12f.md)

### Accessing a key’s properties

- [`dataRepresentation`](privatekey/datarepresentation.md) — A data representation of the private key.
- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Decapsulating shared secrets

- [`decapsulate(_:)`](privatekey/decapsulate(__)~2a9329.md) — Decapsulates the encapsulated shared secret

### Initializers

- [`init(accessControl:)`](privatekey/init(accesscontrol_)~d2dc3e.md)
- [`init(dataRepresentation:)`](privatekey/init(datarepresentation_)~ef94b5.md)

## Relationships

### Conforms To

- [`KEMPrivateKey`](../../kemprivatekey.md) — The private key for a key encapsulation mechanism.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
