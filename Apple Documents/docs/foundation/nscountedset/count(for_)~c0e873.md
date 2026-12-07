---
title: "count(for:)"
path: /documentation/foundation/nscountedset/count(for:)
url: https://developer.apple.com/documentation/foundation/nscountedset/count(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# count(for:)

*Instance Method*

Returns the count associated with a given object in the set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func count(for object: Any) -> Int
```

## Parameters

- `object`: The object for which to return the count.

## Return Value

The count associated with `object` in the set, which can be thought of as the number of occurrences of `object` present in the set.

## See Also

### Related Documentation

- [`count`](../nsset/count.md) — The number of members in the set.

### Examining a Counted Set

- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the set once, independent of its count.
