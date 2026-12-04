---
title: "open(_:using:)"
path: /documentation/cryptokit/chachapoly/open(_:using:)
url: https://developer.apple.com/documentation/cryptokit/chachapoly/open(_:using:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# open(_:using:)

*Type Method*

Decrypts the message and verifies its authenticity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func open(_ sealedBox: ChaChaPoly.SealedBox, using key: SymmetricKey) throws -> Data
```

## Parameters

- `sealedBox`: The sealed box to open.
- `key`: The cryptographic key that was used to seal the message.

## Return Value

The original plaintext message that was sealed in the box, as long as the correct key is used and authentication succeeds. The call throws an error if decryption or authentication fail.

## See Also

### Decrypting and verifying the message

- [`open(_:using:authenticating:)`](open(__using_authenticating_)~1400c5.md) — Decrypts the message and verifies the authenticity of both the encrypted message and additional data.
