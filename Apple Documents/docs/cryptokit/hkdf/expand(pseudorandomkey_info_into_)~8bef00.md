---
title: "expand(pseudoRandomKey:info:into:)"
path: /documentation/cryptokit/hkdf/expand(pseudorandomkey:info:into:)
url: https://developer.apple.com/documentation/cryptokit/hkdf/expand(pseudorandomkey:info:into:)
kind: method
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# expand(pseudoRandomKey:info:into:)

*Type Method*

Expands cryptographically strong key material into a derived symmetric key.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static func expand(pseudoRandomKey prk: RawSpan, info: RawSpan?, into output: inout OutputRawSpan)
```

## Parameters

- `prk`: A pseudorandom, cryptographically strong key generated from the `extract(inputKeyMaterial:salt:)` function.
- `info`: The shared information to use for key derivation.

## Discussion

Generate cryptographically strong key material to use with this function by calling `extract(inputKeyMaterial:salt:)`.
