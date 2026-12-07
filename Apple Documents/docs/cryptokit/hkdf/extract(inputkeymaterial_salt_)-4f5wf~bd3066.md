---
title: "extract(inputKeyMaterial:salt:)"
path: /documentation/cryptokit/hkdf/extract(inputkeymaterial:salt:)-4f5wf
url: https://developer.apple.com/documentation/cryptokit/hkdf/extract(inputkeymaterial:salt:)-4f5wf
kind: method
module: Apple CryptoKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# extract(inputKeyMaterial:salt:)

*Type Method*

Creates cryptographically strong key material from a main key or passcode that you specify.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
static func extract<Salt>(inputKeyMaterial: SymmetricKey, salt: Salt?) -> HashedAuthenticationCode<H> where Salt : DataProtocol
```

## Parameters

- `inputKeyMaterial`: The main key or passcode the derivation function uses to derive a key.
- `salt`: The salt to use for key derivation.

## Return Value

A pseudorandom, cryptographically strong key in the form of a hashed authentication code.

## Discussion

Generate a derived symmetric key from the cryptographically strong key material this function creates by calling [`expand(pseudoRandomKey:info:outputByteCount:)`](expand(pseudorandomkey_info_outputbytecount_)~54e753.md).
