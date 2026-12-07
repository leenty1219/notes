---
title: "HPKE.Sender"
path: /documentation/cryptokit/hpke/sender
url: https://developer.apple.com/documentation/cryptokit/hpke/sender
kind: struct
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKE.Sender

*Structure*

A type that represents the sending side of an HPKE message exchange.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Sender
```

## Overview

To create encrypted messages, initialize a `Sender` specifying the appropriate cipher suite, the recipient’s public key, and the additional cryptographic material relevant to your chosen mode of operation. Call [`seal(_:)`](sender/seal(__)~4e5fa9.md) or [`seal(_:authenticating:)`](sender/seal(__authenticating_)~110d75.md) on the `Sender` instance for each message in turn to retrieve its ciphertext. The recipient of the messages needs to process them in the same order as the `Sender`, using the same encryption mode, cipher suite, and key schedule information (`info`), as well as the `Sender`’s [`encapsulatedKey`](sender/encapsulatedkey.md).

## Topics

### Initializers

- [`init(recipientKey:ciphersuite:info:)`](sender/init(recipientkey_ciphersuite_info_)-56p88~0da357.md) — Creates a sender in base mode.
- [`init(recipientKey:ciphersuite:info:)`](sender/init(recipientkey_ciphersuite_info_)-swk5~7fe665.md) — Creates a sender in base mode.
- [`init(recipientKey:ciphersuite:info:authenticatedBy:)`](sender/init(recipientkey_ciphersuite_info_authenticatedby_)~b540dc.md) — Creates a sender in authentication mode.
- [`init(recipientKey:ciphersuite:info:authenticatedBy:presharedKey:presharedKeyIdentifier:)`](sender/init(recipientkey_ciphersuite_info_authenticatedby_presharedkey_presharedkeyidentifier_)~7fda3b.md) — Creates a sender in authentication and preshared key mode.
- [`init(recipientKey:ciphersuite:info:presharedKey:presharedKeyIdentifier:)`](sender/init(recipientkey_ciphersuite_info_presharedkey_presharedkeyidentifier_)~b5cef7.md) — Creates a sender in preshared key (PSK) mode.

### Instance Properties

- [`encapsulatedKey`](sender/encapsulatedkey.md) — The encapsulated symmetric key that the recipient uses to decrypt messages.

### Instance Methods

- [`exportSecret(context:outputByteCount:)`](sender/exportsecret(context_outputbytecount_)~bc067f.md) — Exports a secret given domain-separation context and the desired output length.
- [`seal(_:)`](sender/seal(__)~4e5fa9.md) — Encrypts the given cleartext message.
- [`seal(_:authenticating:)`](sender/seal(__authenticating_)~110d75.md) — Encrypts the given cleartext message and attaches additional authenticated data.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sending and receiving messages

- [`HPKE.Recipient`](recipient.md) — A type that represents the receiving side of an HPKE message exchange.
