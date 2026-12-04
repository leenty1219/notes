---
title: "HPKE.Recipient"
path: /documentation/cryptokit/hpke/recipient
url: https://developer.apple.com/documentation/cryptokit/hpke/recipient
kind: struct
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKE.Recipient

*Structure*

A type that represents the receiving side of an HPKE message exchange.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Recipient
```

## Overview

To decrypt and verify the identity of encrypted messages, initialize a `Recipient` specifying the appropriate cipher suite, the receiver’s private key, the encapsulated symmetric key, and the additional cryptographic material relevant to your chosen mode of operation. Call [`open(_:)`](recipient/open(__)~0a9108.md) or [`open(_:authenticating:)`](recipient/open(__authenticating_)~2416f1.md) on the `Recipient` instance for each message in turn to retrieve its cleartext. The recipient of the messages needs to process them in the same order as the `Sender`, using the same cipher suite, encryption mode, and key schedule information (`info` data). Use a separate `Recipient` instance for each stream of messages.

## Topics

### Initializers

- [`init(privateKey:ciphersuite:info:encapsulatedKey:)`](recipient/init(privatekey_ciphersuite_info_encapsulatedkey_)-6jqhf~a41abc.md) — Creates a recipient in base mode.
- [`init(privateKey:ciphersuite:info:encapsulatedKey:)`](recipient/init(privatekey_ciphersuite_info_encapsulatedkey_)-7v86b~6c3453.md) — Creates a recipient in base mode.
- [`init(privateKey:ciphersuite:info:encapsulatedKey:authenticatedBy:)`](recipient/init(privatekey_ciphersuite_info_encapsulatedkey_authenticatedby_)~686ceb.md) — Creates a recipient in authentication mode.
- [`init(privateKey:ciphersuite:info:encapsulatedKey:authenticatedBy:presharedKey:presharedKeyIdentifier:)`](recipient/init(privatekey_ciphersuite_info_encapsulatedkey_authenticatedby_presharedkey_presharedkeyidentifier_)~c76d79.md) — Creates a recipient in authentication and preshared key mode.
- [`init(privateKey:ciphersuite:info:encapsulatedKey:presharedKey:presharedKeyIdentifier:)`](recipient/init(privatekey_ciphersuite_info_encapsulatedkey_presharedkey_presharedkeyidentifier_)~17159d.md) — Creates a recipient in preshared key (PSK) mode.

### Instance Methods

- [`exportSecret(context:outputByteCount:)`](recipient/exportsecret(context_outputbytecount_)~bc067f.md) — Exports a secret given domain-separation context and the desired output length.
- [`open(_:)`](recipient/open(__)~0a9108.md) — Decrypts a message, if the ciphertext is valid.
- [`open(_:authenticating:)`](recipient/open(__authenticating_)~2416f1.md) — Decrypts a message, if the ciphertext is valid, verifying the integrity of additional authentication data.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sending and receiving messages

- [`HPKE.Sender`](sender.md) — A type that represents the sending side of an HPKE message exchange.
