---
title: "init(set:)"
path: /documentation/foundation/nscountedset/init(set:)
url: https://developer.apple.com/documentation/foundation/nscountedset/init(set:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(set:)

*Initializer*

Returns a counted set object initialized with the contents of a given set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(set: Set<AnyHashable>)
```

## Parameters

- `set`: An set of objects to add to the new set.

## Return Value

An initialized counted set object with the contents of `set`. The returned object might be different than the original receiver.

## See Also

### Related Documentation

- [`init(set:)`](../nsset/init(set_)-1xovx~1ef478.md) — Initializes a newly allocated set and adds to it objects from another given set.

### Initializing a Counted Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Returns a counted set object initialized with the contents of a given array.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns a counted set object initialized with enough memory to hold a given number of objects.
