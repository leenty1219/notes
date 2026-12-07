---
title: "initWithContentsOfURL:"
path: /documentation/foundation/nsmutablearray/initwithcontentsofurl:
url: https://developer.apple.com/documentation/foundation/nsmutablearray/initwithcontentsofurl:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# initWithContentsOfURL:

*Instance Method*

Initialized a newly allocated mutable array with the contents of the location specified by a given URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (NSMutableArray<id> *) initWithContentsOfURL:(NSURL *) url;
```

## Parameters

- `url`: The location of a file containing a string representation of a mutable array produced by [`write(to:atomically:)`](../nsarray/write(to_atomically_)~8021e2.md) method.

## Return Value

A mutable array initialized to contain the contents specified by `aURL`. Returns `nil` if the location can’t be opened or if the contents of the location can’t be parsed into a mutable array. The returned objects must be different than the original receiver.

## Discussion

The array representation at the location identified by `aURL` must contain only property list objects (`NSString`, `NSData`,`NSDate`, `NSNumber`, `NSArray`, or `NSDictionary` objects). The objects contained by this array are immutable, even if the array is mutable.

## See Also

### Related Documentation

- [`write(to:atomically:)`](../nsarray/write(to_atomically_)~8021e2.md) — Writes the contents of the array to the location specified by a given URL. *(deprecated)*

### Creating and Initializing a Mutable Array

- [`arrayWithCapacity:`](arraywithcapacity_~ae1535.md) — Creates and returns an `NSMutableArray` object with enough allocated memory to initially hold a given number of objects.
- [`arrayWithContentsOfFile:`](arraywithcontentsoffile_~dc643e.md) — Creates and returns a mutable array containing the contents of the file specified by the given path.
- [`init()`](init().md) — Initializes a newly allocated array.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an array, initialized with enough memory to initially hold a given number of objects.
- [`initWithContentsOfFile:`](initwithcontentsoffile_~ae9a5f.md) — Initializes a newly allocated mutable array with the contents of the file specified by a given path
