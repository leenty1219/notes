---
title: "init(rawRepresentation:)"
path: /documentation/cryptokit/mlkem1024/publickey/init(rawrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/publickey/init(rawrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(rawRepresentation:)

*Initializer*

Initializes a public key from a raw representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<D>(rawRepresentation: D) throws where D : DataProtocol
```

## Parameters

- `rawRepresentation`: Data that represents the public key.
