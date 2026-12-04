---
title: "store(in:)"
path: /documentation/combine/anycancellable/store(in:)-6cr9i
url: https://developer.apple.com/documentation/combine/anycancellable/store(in:)-6cr9i
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# store(in:)

*Instance Method*

Stores this type-erasing cancellable instance in the specified collection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final func store<C>(in collection: inout C) where C : RangeReplaceableCollection, C.Element == AnyCancellable
```

## Parameters

- `collection`: The collection in which to store this [`AnyCancellable`](../anycancellable.md).

## See Also

### Storing instances

- [`store(in:)`](store(in_)-3hyxs~ad27dd.md) — Stores this type-erasing cancellable instance in the specified set.
