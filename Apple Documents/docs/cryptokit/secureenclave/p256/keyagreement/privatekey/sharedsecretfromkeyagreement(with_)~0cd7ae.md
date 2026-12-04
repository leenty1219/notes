---
title: "sharedSecretFromKeyAgreement(with:)"
path: /documentation/cryptokit/secureenclave/p256/keyagreement/privatekey/sharedsecretfromkeyagreement(with:)
url: https://developer.apple.com/documentation/cryptokit/secureenclave/p256/keyagreement/privatekey/sharedsecretfromkeyagreement(with:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# sharedSecretFromKeyAgreement(with:)

*Instance Method*

Computes a shared secret with the provided public key from another party.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func sharedSecretFromKeyAgreement(with publicKeyShare: P256.KeyAgreement.PublicKey) throws -> SharedSecret
```

## Parameters

- `publicKeyShare`: The public key from another party to be combined with the private key from this user to create the shared secret.

## Return Value

The computed shared secret.

## See Also

### Creating a shared secret

- [`SharedSecret`](../../../../sharedsecret.md) — A key agreement result from which you can derive a symmetric cryptographic key.
