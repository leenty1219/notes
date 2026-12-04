---
title: "extract(inputKeyMaterial:salt:)"
path: /documentation/cryptokit/hkdf/extract(inputkeymaterial:salt:)-7qmzj
url: https://developer.apple.com/documentation/cryptokit/hkdf/extract(inputkeymaterial:salt:)-7qmzj
kind: method
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# extract(inputKeyMaterial:salt:)

*Type Method*

Creates cryptographically strong key material from a main key or passcode that you specify.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static func extract(inputKeyMaterial: SymmetricKey, salt: RawSpan?) -> HashedAuthenticationCode<H>
```

## Parameters

- `inputKeyMaterial`: The main key or passcode the derivation function uses to derive a key.
- `salt`: The salt to use for key derivation.

## Return Value

A pseudorandom, cryptographically strong key in the form of a hashed authentication code.

## Discussion

Generate a derived symmetric key from the cryptographically strong key material this function creates by calling [`expand(pseudoRandomKey:info:outputByteCount:)`](expand(pseudorandomkey_info_outputbytecount_)~54e753.md).
