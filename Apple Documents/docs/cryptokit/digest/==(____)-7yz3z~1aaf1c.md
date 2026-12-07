---
title: "==(_:_:)"
path: /documentation/cryptokit/digest/==(_:_:)-7yz3z
url: https://developer.apple.com/documentation/cryptokit/digest/==(_:_:)-7yz3z
kind: op
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ==(_:_:)

*Operator*

Determines whether a digest is equivalent to a collection of contiguous bytes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func == <D>(lhs: Self, rhs: D) -> Bool where D : DataProtocol
```

## Parameters

- `lhs`: A digest to compare.
- `rhs`: A collection of contiguous bytes to compare.

## Return Value

A Boolean value that’s `true` if the digest is equivalent to the collection of binary data.

## See Also

### Comparing digests

- [`==(_:_:)`](==(____)-6m59k~c82dc2.md) — Determines whether two digests are equal.
