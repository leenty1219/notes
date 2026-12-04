---
title: "store(in:)"
path: /documentation/combine/cancellable/store(in:)-35vnt
url: https://developer.apple.com/documentation/combine/cancellable/store(in:)-35vnt
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# store(in:)

*Instance Method*

Stores this cancellable instance in the specified collection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func store<C>(in collection: inout C) where C : RangeReplaceableCollection, C.Element == AnyCancellable
```

## Parameters

- `collection`: The collection in which to store this [`Cancellable`](../cancellable.md).

## See Also

### Storing instances

- [`store(in:)`](store(in_)-95sfl~966b24.md) — Stores this cancellable instance in the specified set.
