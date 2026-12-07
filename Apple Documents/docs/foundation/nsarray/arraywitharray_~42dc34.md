---
title: "arrayWithArray:"
path: /documentation/foundation/nsarray/arraywitharray:
url: https://developer.apple.com/documentation/foundation/nsarray/arraywitharray:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# arrayWithArray:

*Type Method*

Creates and returns an array containing the objects in another given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) arrayWithArray:(NSArray<id> *) array;
```

## Parameters

- `array`: An array.

## Return Value

An array containing the objects in `anArray`.

## See Also

### Related Documentation

- [`initWithObjects:`](initwithobjects_~36b189.md) — Initializes a newly allocated array by placing in it the objects in the argument list.

### Creating an Array

- [`array`](array.md) — Creates and returns an empty array.
- [`arrayWithContentsOfFile:`](arraywithcontentsoffile_~dc643e.md) — Creates and returns an array containing the contents of the file specified by a given path. *(deprecated)*
- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns an array containing a given object.
- [`arrayWithObjects:`](arraywithobjects_~1be4fb.md) — Creates and returns an array containing the objects in the argument list.
- [`init(objects:count:)`](init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.
