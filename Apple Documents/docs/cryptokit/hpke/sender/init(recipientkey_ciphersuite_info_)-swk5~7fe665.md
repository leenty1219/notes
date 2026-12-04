---
title: "init(recipientKey:ciphersuite:info:)"
path: /documentation/cryptokit/hpke/sender/init(recipientkey:ciphersuite:info:)-swk5
url: https://developer.apple.com/documentation/cryptokit/hpke/sender/init(recipientkey:ciphersuite:info:)-swk5
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(recipientKey:ciphersuite:info:)

*Initializer*

Creates a sender in base mode.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<PK>(recipientKey: PK, ciphersuite: HPKE.Ciphersuite, info: Data) throws where PK : HPKEKEMPublicKey
```

## Parameters

- `recipientKey`: The recipient’s public key for encrypting the messages.
- `ciphersuite`: The cipher suite that defines the cryptographic algorithms to use.
- `info`: Data that the key derivation function uses to compute the symmetric key material. The sender and the recipient need to use the same `info` data.

## Discussion

The `Sender` encrypts messages in base mode with a symmetric encryption key it derives using a key derivation function (KDF). The KDF uses the key schedule data in `info` as input to generate the key. The `Sender` encapsulates the derived key using the recipient’s public key. You access the encapsulated key using [`encapsulatedKey`](encapsulatedkey.md).

> **Note**
>
> The system throws errors from [`HPKE.Errors`](../errors.md) when it encounters them.
