---
title: "array"
path: /documentation/foundation/nsarray/array
url: https://developer.apple.com/documentation/foundation/nsarray/array
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# array

*Type Method*

Creates and returns an empty array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) array;
```

## Return Value

An empty array.

## Discussion

This method is used by mutable subclasses of `NSArray`.

## See Also

### Related Documentation

- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)

### Creating an Array

- [`arrayWithArray:`](arraywitharray_~42dc34.md) — Creates and returns an array containing the objects in another given array.
- [`arrayWithContentsOfFile:`](arraywithcontentsoffile_~dc643e.md) — Creates and returns an array containing the contents of the file specified by a given path. *(deprecated)*
- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns an array containing a given object.
- [`arrayWithObjects:`](arraywithobjects_~1be4fb.md) — Creates and returns an array containing the objects in the argument list.
- [`init(objects:count:)`](init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.
