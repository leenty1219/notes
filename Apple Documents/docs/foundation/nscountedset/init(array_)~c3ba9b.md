---
title: "init(array:)"
path: /documentation/foundation/nscountedset/init(array:)
url: https://developer.apple.com/documentation/foundation/nscountedset/init(array:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(array:)

*Initializer*

Returns a counted set object initialized with the contents of a given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(array: [Any])
```

## Parameters

- `array`: An array of objects to add to the new set.

## Return Value

An initialized counted set object with the contents of `array`. The returned object might be different than the original receiver.

## See Also

### Related Documentation

- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)
- [`init(array:)`](../nsset/init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.

### Initializing a Counted Set

- [`init(set:)`](init(set_)~4a6c6e.md) — Returns a counted set object initialized with the contents of a given set.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns a counted set object initialized with enough memory to hold a given number of objects.
