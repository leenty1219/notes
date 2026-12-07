---
title: "arrayWithContentsOfFile:"
path: /documentation/foundation/nsmutablearray/arraywithcontentsoffile:
url: https://developer.apple.com/documentation/foundation/nsmutablearray/arraywithcontentsoffile:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# arrayWithContentsOfFile:

*Type Method*

Creates and returns a mutable array containing the contents of the file specified by the given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSMutableArray<id> *) arrayWithContentsOfFile:(NSString *) path;
```

## Parameters

- `path`: The path to a file containing a string representation of a mutable array produced by the [`write(toFile:atomically:)`](../nsarray/write(tofile_atomically_)~b6f42a.md) method.

## Return Value

A mutable array containing the contents of the file specified `aPath`. Returns `nil` if the file can’t be opened or if the contents of the file can’t be parsed into a mutable array.

## Discussion

The mutable array representation in the file identified by `aPath` must contain only property list objects (`NSString`, `NSData`, `NSDate`, `NSNumber`, `NSArray`, or `NSDictionary` objects). For more details, see [Property List Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/Introduction/Introduction.html#//apple_ref/doc/uid/10000048i). The objects contained by this array are immutable even if the array is mutable.

## See Also

### Related Documentation

- [`write(toFile:atomically:)`](../nsarray/write(tofile_atomically_)~b6f42a.md) — Writes the contents of the array to a file at a given path. *(deprecated)*

### Creating and Initializing a Mutable Array

- [`arrayWithCapacity:`](arraywithcapacity_~ae1535.md) — Creates and returns an `NSMutableArray` object with enough allocated memory to initially hold a given number of objects.
- [`init()`](init().md) — Initializes a newly allocated array.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an array, initialized with enough memory to initially hold a given number of objects.
- [`initWithContentsOfFile:`](initwithcontentsoffile_~ae9a5f.md) — Initializes a newly allocated mutable array with the contents of the file specified by a given path
- [`initWithContentsOfURL:`](initwithcontentsofurl_~566b3b.md) — Initialized a newly allocated mutable array with the contents of the location specified by a given URL.
