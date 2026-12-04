---
title: "replace(with:value:)"
path: /documentation/foundation/attributedstring/singleattributetransformer/replace(with:value:)-xg8b
url: https://developer.apple.com/documentation/foundation/attributedstring/singleattributetransformer/replace(with:value:)-xg8b
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# replace(with:value:)

*Instance Method*

Replaces an attribute with a different attribute that a key path identifies.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency mutating func replace<U>(with keyPath: KeyPath<AttributeDynamicLookup, U>, value: U.Value) where U : AttributedStringKey, U.Value : Sendable
```

## Parameters

- `keyPath`: The key path that identifies the new attribute.
- `value`: The value of the new attribute.

## See Also

### Replacing Attributes

- [`replace(with:value:)`](replace(with_value_)-6bn0e~ec54f6.md) — Replaces an attribute with a different attribute.
