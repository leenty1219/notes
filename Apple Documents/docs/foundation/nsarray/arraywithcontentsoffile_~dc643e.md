---
title: "arrayWithContentsOfFile:"
path: /documentation/foundation/nsarray/arraywithcontentsoffile:
url: https://developer.apple.com/documentation/foundation/nsarray/arraywithcontentsoffile:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# arrayWithContentsOfFile:

*Type Method*

Creates and returns an array containing the contents of the file specified by a given path.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```occ
+ (NSArray<id> *) arrayWithContentsOfFile:(NSString *) path;
```

## Parameters

- `path`: The path to a file containing a string representation of an array produced by the [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) method.

## Return Value

An array containing the contents of the file specified by `aPath`. Returns `nil` if the file can’t be opened or if the contents of the file can’t be parsed into an array.

## Discussion

The array representation in the file identified by `aPath` must contain only property list objects (`NSString`, `NSData`, `NSDate`, `NSNumber`, `NSArray`, or `NSDictionary` objects). For more details, see [Property List Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/Introduction/Introduction.html#//apple_ref/doc/uid/10000048i). The objects contained by this array are immutable, even if the array is mutable.

## See Also

### Related Documentation

- [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) — Writes the contents of the array to a file at a given path. *(deprecated)*

### Creating an Array

- [`array`](array.md) — Creates and returns an empty array.
- [`arrayWithArray:`](arraywitharray_~42dc34.md) — Creates and returns an array containing the objects in another given array.
- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns an array containing a given object.
- [`arrayWithObjects:`](arraywithobjects_~1be4fb.md) — Creates and returns an array containing the objects in the argument list.
- [`init(objects:count:)`](init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.
