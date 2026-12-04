---
title: "open(inPlace:using:nonce:authenticating:tag:)"
path: /documentation/cryptokit/aes/gcm/open(inplace:using:nonce:authenticating:tag:)
url: https://developer.apple.com/documentation/cryptokit/aes/gcm/open(inplace:using:nonce:authenticating:tag:)
kind: method
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# open(inPlace:using:nonce:authenticating:tag:)

*Type Method*

Decrypts the message and verifies its authenticity.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static func open(inPlace message: inout MutableRawSpan, using key: SymmetricKey, nonce: AES.GCM.Nonce, authenticating authenticatedData: RawSpan? = nil, tag: RawSpan) throws
```

## Parameters

- `message`: The message, which will be decrypted in place.
- `key`: The cryptographic key that was used to seal the message.
- `nonce`: The nonce used to encrypt the message.
- `authenticatedData`: Additional data that was authenticated.

## Discussion

The call throws an error if decryption or authentication fail.
