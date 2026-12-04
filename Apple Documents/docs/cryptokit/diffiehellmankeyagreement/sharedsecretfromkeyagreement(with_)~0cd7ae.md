---
title: "sharedSecretFromKeyAgreement(with:)"
path: /documentation/cryptokit/diffiehellmankeyagreement/sharedsecretfromkeyagreement(with:)
url: https://developer.apple.com/documentation/cryptokit/diffiehellmankeyagreement/sharedsecretfromkeyagreement(with:)
kind: method
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# sharedSecretFromKeyAgreement(with:)

*Instance Method*

Performs a Diffie-Hellman Key Agreement.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func sharedSecretFromKeyAgreement(with publicKeyShare: Self.PublicKey) throws -> SharedSecret
```

## Parameters

- `publicKeyShare`: The public key share.

## Return Value

The resulting key agreement result.
