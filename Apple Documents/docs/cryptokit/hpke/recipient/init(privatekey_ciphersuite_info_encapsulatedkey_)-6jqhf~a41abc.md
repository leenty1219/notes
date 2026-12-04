---
title: "init(privateKey:ciphersuite:info:encapsulatedKey:)"
path: /documentation/cryptokit/hpke/recipient/init(privatekey:ciphersuite:info:encapsulatedkey:)-6jqhf
url: https://developer.apple.com/documentation/cryptokit/hpke/recipient/init(privatekey:ciphersuite:info:encapsulatedkey:)-6jqhf
kind: init
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(privateKey:ciphersuite:info:encapsulatedKey:)

*Initializer*

Creates a recipient in base mode.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init<SK>(privateKey: SK, ciphersuite: HPKE.Ciphersuite, info: Data, encapsulatedKey: Data) throws where SK : HPKEDiffieHellmanPrivateKey
```

## Parameters

- `privateKey`: The recipient’s private key for decrypting the incoming messages.
- `ciphersuite`: The cipher suite that defines the cryptographic algorithms to use.
- `info`: Data that the key derivation function uses to compute the symmetric key material. The sender and the recipient need to use the same `info` data.
- `encapsulatedKey`: The encapsulated symmetric key that the sender provides.

## Discussion

The `Receiver` decrypts messages in base mode using the encapsulated key with the key schedule information (`info` data).

> **Note**
>
> The system throws errors from [`HPKE.Errors`](../errors.md) when it encounters them.
