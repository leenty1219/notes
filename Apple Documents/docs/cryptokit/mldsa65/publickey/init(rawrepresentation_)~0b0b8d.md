---
title: "init(rawRepresentation:)"
path: /documentation/cryptokit/mldsa65/publickey/init(rawrepresentation:)
url: https://developer.apple.com/documentation/cryptokit/mldsa65/publickey/init(rawrepresentation:)
kind: init
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(rawRepresentation:)

*Initializer*

Parses a public key from a serialized representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<D>(rawRepresentation: D) throws where D : DataProtocol
```

## Parameters

- `rawRepresentation`: The public key, in the FIPS 204 standard serialization format.

## Return Value

The deserialized public key.
