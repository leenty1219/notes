---
title: "objectEnumerator()"
path: /documentation/foundation/nscountedset/objectenumerator()
url: https://developer.apple.com/documentation/foundation/nscountedset/objectenumerator()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objectEnumerator()

*Instance Method*

Returns an enumerator object that lets you access each object in the set once, independent of its count.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objectEnumerator() -> NSEnumerator
```

## Return Value

An enumerator object that lets you access each object in the set once, independent of its count.

## Discussion

If you add a given object to the counted set multiple times, an enumeration of the set will produce that object only once.

You shouldn’t modify the set during enumeration. If you intend to modify the set, use the [`allObjects`](../nsset/allobjects.md) method to create a “snapshot,” then enumerate the snapshot and modify the original set.

## See Also

### Related Documentation

- [`nextObject()`](../nsenumerator/nextobject().md) — Returns the next object from the collection being enumerated.

### Examining a Counted Set

- [`count(for:)`](count(for_)~c0e873.md) — Returns the count associated with a given object in the set.
