---
title: "HKDF"
path: /documentation/cryptokit/hkdf
url: https://developer.apple.com/documentation/cryptokit/hkdf
kind: struct
module: Apple CryptoKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKDF

*Structure*

A standards-based implementation of an HMAC-based Key Derivation Function (HKDF).

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
struct HKDF<H> where H : HashFunction
```

## Overview

The key derivation functions allow you to derive one or more secrets of the size of your choice from a main key or passcode. The key derivation function is compliant with IETF RFC 5869. Use one of the `deriveKey` functions, such as [`deriveKey(inputKeyMaterial:outputByteCount:)`](hkdf/derivekey(inputkeymaterial_outputbytecount_)~a88a18.md) or [`deriveKey(inputKeyMaterial:salt:info:outputByteCount:)`](hkdf/derivekey(inputkeymaterial_salt_info_outputbytecount_)~985234.md), to derive a key from a main secret or passcode in a single function.

To derive a key with more fine-grained control, use `extract(inputKeyMaterial:salt:)` to create cryptographically strong key material in the form of a hashed authentication code, then call [`expand(pseudoRandomKey:info:outputByteCount:)`](hkdf/expand(pseudorandomkey_info_outputbytecount_)~54e753.md) using that key material to generate a symmetric key of the length you specify.

## Topics

### Deriving a key

- [`deriveKey(inputKeyMaterial:outputByteCount:)`](hkdf/derivekey(inputkeymaterial_outputbytecount_)~a88a18.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation.
- [`deriveKey(inputKeyMaterial:info:outputByteCount:)`](hkdf/derivekey(inputkeymaterial_info_outputbytecount_)~cf3562.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with information you specify.
- [`deriveKey(inputKeyMaterial:salt:outputByteCount:)`](hkdf/derivekey(inputkeymaterial_salt_outputbytecount_)~9bf816.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with salt that you specify.
- [`deriveKey(inputKeyMaterial:salt:info:outputByteCount:)`](hkdf/derivekey(inputkeymaterial_salt_info_outputbytecount_)~985234.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with information and salt you specify.

### Controlling key derivation

- [`expand(pseudoRandomKey:info:outputByteCount:)`](hkdf/expand(pseudorandomkey_info_outputbytecount_)~54e753.md) — Expands cryptographically strong key material into a derived symmetric key.

### Type Methods

- [`deriveKey(inputKeyMaterial:salt:info:output:)`](hkdf/derivekey(inputkeymaterial_salt_info_output_)~afc5b3.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with information and salt you specify.
- [`expand(pseudoRandomKey:info:into:)`](hkdf/expand(pseudorandomkey_info_into_)~8bef00.md) — Expands cryptographically strong key material into a derived symmetric key.
- [`extract(inputKeyMaterial:salt:)`](hkdf/extract(inputkeymaterial_salt_)-4f5wf~bd3066.md) — Creates cryptographically strong key material from a main key or passcode that you specify.
- [`extract(inputKeyMaterial:salt:)`](hkdf/extract(inputkeymaterial_salt_)-7qmzj~fea2de.md) — Creates cryptographically strong key material from a main key or passcode that you specify.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
