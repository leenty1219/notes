---
title: "hkdfDerivedSymmetricKey(using:salt:sharedInfo:outputByteCount:)"
path: /documentation/cryptokit/sharedsecret/hkdfderivedsymmetrickey(using:salt:sharedinfo:outputbytecount:)
url: https://developer.apple.com/documentation/cryptokit/sharedsecret/hkdfderivedsymmetrickey(using:salt:sharedinfo:outputbytecount:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# hkdfDerivedSymmetricKey(using:salt:sharedInfo:outputByteCount:)

*Instance Method*

Derives a symmetric encryption key from the secret using HKDF key derivation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func hkdfDerivedSymmetricKey<H, Salt, SI>(using hashFunction: H.Type, salt: Salt, sharedInfo: SI, outputByteCount: Int) -> SymmetricKey where H : HashFunction, Salt : DataProtocol, SI : DataProtocol
```

## Parameters

- `hashFunction`: The hash function to use for key derivation.
- `salt`: The salt to use for key derivation.
- `sharedInfo`: The shared information to use for key derivation.
- `outputByteCount`: The length in bytes of resulting symmetric key.

## Return Value

The derived symmetric key.

## See Also

### Deriving keys

- [`x963DerivedSymmetricKey(using:sharedInfo:outputByteCount:)`](x963derivedsymmetrickey(using_sharedinfo_outputbytecount_)~9a0648.md) — Derives a symmetric encryption key from the secret using x9.63 key derivation.
