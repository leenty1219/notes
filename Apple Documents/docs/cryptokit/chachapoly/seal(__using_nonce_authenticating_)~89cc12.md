---
title: "seal(_:using:nonce:authenticating:)"
path: /documentation/cryptokit/chachapoly/seal(_:using:nonce:authenticating:)
url: https://developer.apple.com/documentation/cryptokit/chachapoly/seal(_:using:nonce:authenticating:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# seal(_:using:nonce:authenticating:)

*Type Method*

Secures the given plaintext message with encryption and an authentication tag that covers both the encrypted data and additional data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func seal<Plaintext, AuthenticatedData>(_ message: Plaintext, using key: SymmetricKey, nonce: ChaChaPoly.Nonce? = nil, authenticating authenticatedData: AuthenticatedData) throws -> ChaChaPoly.SealedBox where Plaintext : DataProtocol, AuthenticatedData : DataProtocol
```

## Parameters

- `message`: The plaintext data to seal.
- `key`: A cryptographic key used to seal the message.
- `nonce`: The nonce the sealing process requires. If you don’t provide a nonce, the method generates a random one by invoking [`init()`](nonce/init().md).
- `authenticatedData`: Additional data to be authenticated.

## Return Value

The sealed message.

## See Also

### Securing the plaintext message

- [`seal(_:using:nonce:)`](seal(__using_nonce_)~46a1a3.md) — Secures the given plaintext message with encryption and an authentication tag.
