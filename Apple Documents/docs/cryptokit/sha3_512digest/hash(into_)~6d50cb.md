---
title: "hash(into:)"
path: /documentation/cryptokit/sha3_512digest/hash(into:)
url: https://developer.apple.com/documentation/cryptokit/sha3_512digest/hash(into:)
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# hash(into:)

*Instance Method*

Hashes the essential components of the digest by feeding them into the given hash function.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func hash(into hasher: inout Hasher)
```

## Parameters

- `hasher`: The hash function to use when combining the components of the digest.

## Discussion

This method is part of the digest’s conformance to Swift standard library’s [`Hashable`](../../swift/hashable.md) protocol, making it possible to compare digests. Don’t confuse that hashing with the cryptographically secure hashing that you use to create the digest in the first place by, for example, calling `SHA3_512/hash(data:)`.
