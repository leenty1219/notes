---
title: "x963DerivedSymmetricKey(using:sharedInfo:outputByteCount:)"
path: /documentation/cryptokit/sharedsecret/x963derivedsymmetrickey(using:sharedinfo:outputbytecount:)
url: https://developer.apple.com/documentation/cryptokit/sharedsecret/x963derivedsymmetrickey(using:sharedinfo:outputbytecount:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# x963DerivedSymmetricKey(using:sharedInfo:outputByteCount:)

*Instance Method*

Derives a symmetric encryption key from the secret using x9.63 key derivation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func x963DerivedSymmetricKey<H, SI>(using hashFunction: H.Type, sharedInfo: SI, outputByteCount: Int) -> SymmetricKey where H : HashFunction, SI : DataProtocol
```

## Parameters

- `hashFunction`: The hash function to use for key derivation.
- `sharedInfo`: The shared information to use for key derivation.
- `outputByteCount`: The length in bytes of resulting symmetric key.

## Return Value

The derived symmetric key.

## See Also

### Deriving keys

- [`hkdfDerivedSymmetricKey(using:salt:sharedInfo:outputByteCount:)`](hkdfderivedsymmetrickey(using_salt_sharedinfo_outputbytecount_)~2e3c48.md) — Derives a symmetric encryption key from the secret using HKDF key derivation.
