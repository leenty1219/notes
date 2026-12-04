---
title: "ChaChaPoly.SealedBox"
path: /documentation/cryptokit/chachapoly/sealedbox
url: https://developer.apple.com/documentation/cryptokit/chachapoly/sealedbox
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ChaChaPoly.SealedBox

*Structure*

A secure container for your data that you access using a cipher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct SealedBox
```

## Overview

Use a sealed box as a container for data that you want to transmit securely. Seal data into a box with one of the cipher algorithms, like [`seal(_:using:nonce:)`](seal(__using_nonce_)~46a1a3.md).

The box holds an encrypted version of the original data, an authentication tag, and the nonce during encryption. The encryption makes the data unintelligible to anyone without the key, while the authentication tag makes it possible for the intended receiver to be sure the data remains intact.

The receiver uses another instance of the same cipher, like the [`open(_:using:)`](open(__using_)~687eb9.md) method, to open the box.

## Topics

### Creating the sealed box

- [`init(combined:)`](sealedbox/init(combined_)~3d5a9f.md) — Creates a sealed box from the given data.
- [`init(nonce:ciphertext:tag:)`](sealedbox/init(nonce_ciphertext_tag_)~f53096.md) — Creates a sealed box from the given tag, nonce, and ciphertext.

### Retrieving the combined contents

- [`combined`](sealedbox/combined.md) — A combined element composed of the tag, the nonce, and the ciphertext.

### Inspecting the component elements

- [`nonce`](sealedbox/nonce.md) — The nonce used to encrypt the data.
- [`ciphertext`](sealedbox/ciphertext.md) — The encrypted data.
- [`tag`](sealedbox/tag.md) — An authentication tag.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
