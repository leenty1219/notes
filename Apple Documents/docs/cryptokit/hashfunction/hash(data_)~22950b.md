---
title: "hash(data:)"
path: /documentation/cryptokit/hashfunction/hash(data:)
url: https://developer.apple.com/documentation/cryptokit/hashfunction/hash(data:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# hash(data:)

*Type Method*

Computes the digest of the bytes in the given data instance and returns the computed digest.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func hash<D>(data: D) -> Self.Digest where D : DataProtocol
```

## Parameters

- `data`: The data whose digest the hash function should compute. This can be any type that conforms to [`DataProtocol`](../../foundation/dataprotocol.md), like [`Data`](../../foundation/data.md) or an array of [`UInt8`](../../swift/uint8.md) instances.

## Return Value

The computed digest of the data.

## Discussion

Use this method if all your data fits into a single data instance. If the data you want to hash is too large, initialize a hash function and use the [`update(data:)`](update(data_)~b24748.md) and [`finalize()`](finalize().md) methods to compute the digest in blocks.
