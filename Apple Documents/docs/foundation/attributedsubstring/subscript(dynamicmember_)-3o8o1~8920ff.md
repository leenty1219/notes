---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributedsubstring/subscript(dynamicmember:)-3o8o1
url: https://developer.apple.com/documentation/foundation/attributedsubstring/subscript(dynamicmember:)-3o8o1
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Returns an attribute value that a key path indicates.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency subscript<K>(dynamicMember keyPath: KeyPath<AttributeDynamicLookup, K>) -> K.Value? where K : AttributedStringKey, K.Value : Sendable { get set }
```

## Discussion

This subscript returns `nil` unless the specified attribute exists, and is present and identical for the entire attributed string or substring. To find portions of the string with consistent attributes, use the [`runs`](runs.md) property.

Getting or setting stringwide attributes with this subscript has `O(n)` behavior in the worst case, where `n` is the number of runs.

## See Also

### Accessing Whole-Substring Attributes

- [`subscript(_:)`](subscript(__)-2hp64~19e749.md) — Returns an attribute value that corresponds to an attributed string key.
- [`AttributeDynamicLookup`](../attributedynamiclookup.md) — A type to support dynamic member lookup of attributes and containers.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-548k0~b93f5a.md) — Returns a scoped attribute container that a key path indicates.
- [`ScopedAttributeContainer`](../scopedattributecontainer.md) — An attribute container that allows dynamic member lookup of its contents within the specified attribute scope.
