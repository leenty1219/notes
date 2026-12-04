---
title: "HPKE.Errors"
path: /documentation/cryptokit/hpke/errors
url: https://developer.apple.com/documentation/cryptokit/hpke/errors
kind: enum
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKE.Errors

*Enumeration*

Hybrid public key encryption (HPKE) errors that CryptoKit uses.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum Errors
```

## Topics

### Enumeration Cases

- [`HPKE.Errors.ciphertextTooShort`](errors/ciphertexttooshort.md) — The ciphertext is too short.
- [`HPKE.Errors.expectedPSK`](errors/expectedpsk.md) — The PSK is nil and the object is in PSK mode, or in authentication and PSK mode.
- [`HPKE.Errors.exportOnlyMode`](errors/exportonlymode.md) — The object is in export-only mode and received a request to encrypt or decrypt data.
- [`HPKE.Errors.inconsistentCiphersuiteAndKey`](errors/inconsistentciphersuiteandkey.md) — The supplied encryption key is incompatible with the requested cipher suite.
- [`HPKE.Errors.inconsistentPSKInputs`](errors/inconsistentpskinputs.md) — The PSK is nil and the PSK ID isn’t nil, or the PSK ID is nil and the PSK isn’t nil.
- [`HPKE.Errors.inconsistentParameters`](errors/inconsistentparameters.md) — The parameters for initializing an HPKE sender or receiver are inconsistent.
- [`HPKE.Errors.outOfRangeSequenceNumber`](errors/outofrangesequencenumber.md) — The sequence number for encrypting or decrypting the message is out of range.
- [`HPKE.Errors.unexpectedPSK`](errors/unexpectedpsk.md) — The PSK isn’t nil and the object is in base mode, or in authentication mode.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
