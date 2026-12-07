---
title: "SecureEnclave.MLDSA65.PrivateKey"
path: /documentation/cryptokit/secureenclave/mldsa65/privatekey
url: https://developer.apple.com/documentation/cryptokit/secureenclave/mldsa65/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# SecureEnclave.MLDSA65.PrivateKey

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PrivateKey
```

## Topics

### Initializers

- [`init(accessControl:)`](privatekey/init(accesscontrol_)~d2dc3e.md)
- [`init(accessControl:authenticationContext:)`](privatekey/init(accesscontrol_authenticationcontext_)~a5b8d9.md)
- [`init(dataRepresentation:)`](privatekey/init(datarepresentation_)~ef94b5.md)
- [`init(dataRepresentation:authenticationContext:)`](privatekey/init(datarepresentation_authenticationcontext_)~c0e12f.md)

### Instance Properties

- [`dataRepresentation`](privatekey/datarepresentation.md) — A data representation of the private key.
- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Instance Methods

- [`signature(for:)`](privatekey/signature(for_)~63a1c0.md) — Generates a MLDSA65 signature
- [`signature(for:context:)`](privatekey/signature(for_context_)~e1305c.md) — Generates a MLDSA65 signature, with context

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
