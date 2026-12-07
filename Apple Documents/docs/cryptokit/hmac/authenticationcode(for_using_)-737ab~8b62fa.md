---
title: "authenticationCode(for:using:)"
path: /documentation/cryptokit/hmac/authenticationcode(for:using:)-737ab
url: https://developer.apple.com/documentation/cryptokit/hmac/authenticationcode(for:using:)-737ab
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# authenticationCode(for:using:)

*Type Method*

Computes a message authentication code for the given data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func authenticationCode<D>(for data: D, using key: SymmetricKey) -> HMAC<H>.MAC where D : DataProtocol
```

## Parameters

- `data`: The data for which to compute the authentication code.
- `key`: The symmetric key used to secure the computation.

## Return Value

The message authentication code.
