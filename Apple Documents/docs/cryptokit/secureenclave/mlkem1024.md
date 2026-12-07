---
title: "SecureEnclave.MLKEM1024"
path: /documentation/cryptokit/secureenclave/mlkem1024
url: https://developer.apple.com/documentation/cryptokit/secureenclave/mlkem1024
kind: enum
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# SecureEnclave.MLKEM1024

*Enumeration*

An implementation of the MLKEM1024 key encapsulation mechanism that operates within the Secure Enclave.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum MLKEM1024
```

## Topics

### Keys

- [`SecureEnclave.MLKEM1024.PrivateKey`](mlkem1024/privatekey.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using the secure enclave

- [`SecureEnclave.P256`](p256.md) — An elliptic curve that enables NIST P-256 signatures and key agreement within the Secure Enclave.
- [`SecureEnclave.MLKEM768`](mlkem768.md) — An implementation of the MLKEM768 key encapsulation mechanism that operates within the Secure Enclave.
