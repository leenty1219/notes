---
title: "hash(bytes:)"
path: /documentation/cryptokit/hashfunction/hash(bytes:)
url: https://developer.apple.com/documentation/cryptokit/hashfunction/hash(bytes:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# hash(bytes:)

*Type Method*

Computes a digest of a span of bytes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) static func hash(bytes: RawSpan) -> Self.Digest
```

## Parameters

- `bytes`: The bytes to be hashed.

## Return Value

The computed digest.
