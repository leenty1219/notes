---
title: "open(_:using:authenticating:)"
path: /documentation/cryptokit/chachapoly/open(_:using:authenticating:)
url: https://developer.apple.com/documentation/cryptokit/chachapoly/open(_:using:authenticating:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# open(_:using:authenticating:)

*Type Method*

Decrypts the message and verifies the authenticity of both the encrypted message and additional data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func open<AuthenticatedData>(_ sealedBox: ChaChaPoly.SealedBox, using key: SymmetricKey, authenticating authenticatedData: AuthenticatedData) throws -> Data where AuthenticatedData : DataProtocol
```

## Parameters

- `sealedBox`: The sealed box to open.
- `key`: The cryptographic key that was used to seal the message.
- `authenticatedData`: Additional data that was authenticated.

## Return Value

The original plaintext message that was sealed in the box, as long as the correct key is used and authentication succeeds. The call throws an error if decryption or authentication fail.

## See Also

### Decrypting and verifying the message

- [`open(_:using:)`](open(__using_)~687eb9.md) — Decrypts the message and verifies its authenticity.
