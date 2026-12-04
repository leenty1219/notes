---
title: "init(contentsOfFile:)"
path: /documentation/foundation/nsarray/init(contentsoffile:)
url: https://developer.apple.com/documentation/foundation/nsarray/init(contentsoffile:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# init(contentsOfFile:)

*Initializer*

Initializes a newly allocated array with the contents of the file specified by a given path.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
convenience init?(contentsOfFile path: String)
```

## Parameters

- `path`: The path to a file containing a representation of an array produced by the [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) method.

## Return Value

An array initialized to contain the contents of the file specified by `aPath` or `nil` if the file can’t be opened or the contents of the file can’t be parsed into an array. The returned object might be different than the original receiver.

## Discussion

The array representation in the file identified by `aPath` must contain only property list objects (`NSString`, `NSData`, `NSArray`, or `NSDictionary` objects). The objects contained by this array are immutable, even if the array is mutable.

## See Also

### Related Documentation

- [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) — Writes the contents of the array to a file at a given path. *(deprecated)*

### Initializing an Array

- [`init()`](init().md) — Initializes a newly allocated array.
- [`init(array:)`](init(array_)-o72h~5ad643.md) — Initializes a newly allocated array by placing in it the objects contained in a given array.
- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated array using `anArray` as the source of data objects for the array.
- [`init(objects:count:)`](init(objects_count_)-5odxv~ae80d8.md) — Initializes a newly allocated array to include a given number of objects from a given C array.
