---
title: "generate()"
path: /documentation/cryptokit/kemprivatekey/generate()
url: https://developer.apple.com/documentation/cryptokit/kemprivatekey/generate()
kind: method
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# generate()

*Type Method*

Generates a new random private key.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func generate() throws -> Self
```

## Return Value

The generated private key.

## Discussion

Give the [`publicKey`](publickey-swift.property.md) to another person so that they can encapsulate shared secrets that you recover by calling [`decapsulate(_:)`](decapsulate(__)~2a9329.md).
