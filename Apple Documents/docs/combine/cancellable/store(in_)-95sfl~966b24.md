---
title: "store(in:)"
path: /documentation/combine/cancellable/store(in:)-95sfl
url: https://developer.apple.com/documentation/combine/cancellable/store(in:)-95sfl
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# store(in:)

*Instance Method*

Stores this cancellable instance in the specified set.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func store(in set: inout Set<AnyCancellable>)
```

## Parameters

- `set`: The set in which to store this [`Cancellable`](../cancellable.md).

## See Also

### Storing instances

- [`store(in:)`](store(in_)-35vnt~3dabb6.md) — Stores this cancellable instance in the specified collection.
