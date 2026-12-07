---
title: "Regions"
path: /documentation/foundation/dataprotocol/regions-swift.associatedtype
url: https://developer.apple.com/documentation/foundation/dataprotocol/regions-swift.associatedtype
kind: associatedtype
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Regions

*Associated Type*

A type that represents a collection of contiguous parts that make up the type conforming to a data protocol.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
associatedtype Regions : BidirectionalCollection where Self.Regions.Element : ContiguousBytes, Self.Regions.Element : DataProtocol, Self.Regions.Element.SubSequence : ContiguousBytes
```

## See Also

### Accessing Backing Storage

- [`regions`](regions-swift.property.md) — A collection of buffers that make up the whole of the type conforming to a data protocol.
