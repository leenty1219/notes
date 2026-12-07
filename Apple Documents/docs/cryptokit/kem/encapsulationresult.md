---
title: "KEM.EncapsulationResult"
path: /documentation/cryptokit/kem/encapsulationresult
url: https://developer.apple.com/documentation/cryptokit/kem/encapsulationresult
kind: struct
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# KEM.EncapsulationResult

*Structure*

The result of a key encapsulation operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct EncapsulationResult
```

## Topics

### Initializers

- [`init(sharedSecret:encapsulated:)`](encapsulationresult/init(sharedsecret_encapsulated_)~32bb97.md) — Initializes a key encapsulation result.

### Instance Properties

- [`encapsulated`](encapsulationresult/encapsulated.md) — The encapsulated representation of the shared secret.
- [`sharedSecret`](encapsulationresult/sharedsecret.md) — The shared secret.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
