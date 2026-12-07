---
title: "generate()"
path: /documentation/cryptokit/kemonetimeprivatekey/generate()
url: https://developer.apple.com/documentation/cryptokit/kemonetimeprivatekey/generate()
kind: method
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# generate()

*Type Method*

Generates a new random private key.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static func generate() throws -> Self
```

## Return Value

The generated private key.

## Discussion

Give the [`publicKey`](publickey-swift.property.md) to another person so that they can encapsulate shared secrets that you recover by calling [`decapsulate(_:)`](decapsulate(__)~2a9329.md).
