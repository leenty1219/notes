---
title: "KEM"
path: /documentation/cryptokit/kem
url: https://developer.apple.com/documentation/cryptokit/kem
kind: enum
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# KEM

*Enumeration*

A key encapsulation mechanism.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum KEM
```

## Overview

Use a key encapsulation mechanism (KEM) to protect a symmetric cryptographic key that you share with another party.

## Topics

### Defining encapsulation outputs

- [`KEM.EncapsulationResult`](kem/encapsulationresult.md) — The result of a key encapsulation operation.

### Handling errors

- [`KEM.Errors`](kem/errors.md) — Errors that CryptoKit throws when it encounters problems in key encapsulation mechanism (KEM) operations.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Key encapsulation mechanisms (KEM)

- [`MLKEM768`](mlkem768.md) — The Module-Lattice key encapsulation mechanism (KEM).
- [`MLKEM1024`](mlkem1024.md) — The Module-Lattice key encapsulation mechanism (KEM).
- [`XWingMLKEM768X25519`](xwingmlkem768x25519.md) — The X-Wing (ML-KEM768 with X25519) Key Encapsulation Mechanism, defined in https://datatracker.ietf.org/doc/html/draft-connolly-cfrg-xwing-kem-06
