---
title: "HMAC"
path: /documentation/cryptokit/hmac
url: https://developer.apple.com/documentation/cryptokit/hmac
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HMAC

*Structure*

A hash-based message authentication algorithm.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct HMAC<H> where H : HashFunction
```

## Overview

Use hash-based message authentication to create a code with a value that’s dependent on both a block of data and a symmetric cryptographic key. Another party with access to the data and the same secret key can compute the code again and compare it to the original to detect whether the data changed. This serves a purpose similar to digital signing and verification, but depends on a shared symmetric key instead of public-key cryptography.

As with digital signing, the data isn’t hidden by this process. When you need to encrypt the data as well as authenticate it, use a cipher like [`AES`](aes.md) or [`ChaChaPoly`](chachapoly.md) to put the data into a sealed box (an instance of [`AES.GCM.SealedBox`](aes/gcm/sealedbox.md) or [`ChaChaPoly.SealedBox`](chachapoly/sealedbox.md)).

## Topics

### Getting a key

- [`HMAC.Key`](hmac/key.md) — An alias for the symmetric key type used to compute or verify a message authentication code.
- [`SymmetricKey`](symmetrickey.md) — A symmetric cryptographic key.

### Working with codes

- [`HMAC.MAC`](hmac/mac.md) — An alias for a hash-based message authentication code.
- [`HashedAuthenticationCode`](hashedauthenticationcode.md) — A hash-based message authentication code.
- [`MessageAuthenticationCode`](messageauthenticationcode.md) — A type that represents a message authentication code.

### Creating an authentication code iteratively

- [`init(key:)`](hmac/init(key_)~e2d317.md) — Creates a message authentication code generator.
- [`update(data:)`](hmac/update(data_)~b24748.md) — Updates the message authentication code computation with a block of data.
- [`finalize()`](hmac/finalize().md) — Finalizes the message authentication computation and returns the computed code.

### Checking an authentication code

- [`isValidAuthenticationCode(_:authenticating:using:)`](hmac/isvalidauthenticationcode(__authenticating_using_)-8ezmw~8da2e4.md) — Returns a Boolean value indicating whether the given message authentication code is valid for a block of data.
- [`isValidAuthenticationCode(_:authenticating:using:)`](hmac/isvalidauthenticationcode(__authenticating_using_)-5jbc8~edccee.md) — Returns a Boolean value indicating whether the given message authentication code is valid for a block of data stored in a buffer.
- [`isValidAuthenticationCode(_:authenticating:using:)`](hmac/isvalidauthenticationcode(__authenticating_using_)-5ilt9~8647ee.md) — Returns a Boolean value indicating whether the given message authentication code represented as contiguous bytes is valid for a block of data.

### Instance Methods

- [`update(bytes:)`](hmac/update(bytes_)~1f502c.md)

### Type Methods

- [`authenticationCode(for:using:)`](hmac/authenticationcode(for_using_)-737ab~8b62fa.md) — Computes a message authentication code for the given data.
- [`authenticationCode(for:using:)`](hmac/authenticationcode(for_using_)-heea~2a7bdc.md) — Computes a message authentication code for the given data.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Message authentication codes

- [`SymmetricKey`](symmetrickey.md) — A symmetric cryptographic key.
- [`SymmetricKeySize`](symmetrickeysize.md) — The sizes that a symmetric cryptographic key can take.
