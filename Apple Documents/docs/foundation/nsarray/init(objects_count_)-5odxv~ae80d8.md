---
title: "init(objects:count:)"
path: /documentation/foundation/nsarray/init(objects:count:)-5odxv
url: https://developer.apple.com/documentation/foundation/nsarray/init(objects:count:)-5odxv
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(objects:count:)

*Initializer*

Initializes a newly allocated array to include a given number of objects from a given C array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(objects: UnsafePointer<AnyObject>?, count cnt: Int)
```

## Parameters

- `objects`: A C array of objects.
- `cnt`: The number of values from the `objects` C array to include in the new array. This number will be the count of the new array—it must not be negative or greater than the number of elements in `objects`.

## Return Value

A newly allocated array including the first `count` objects from `objects`. The returned object might be different than the original receiver.

## Discussion

Elements are added to the new array in the same order they appear in `objects`, up to but not including index `count`.

After an immutable array has been initialized in this way, it can’t be modified.

This method is a designated initializer.

## See Also

### Initializing an Array

- [`init()`](init().md) — Initializes a newly allocated array.
- [`init(array:)`](init(array_)-o72h~5ad643.md) — Initializes a newly allocated array by placing in it the objects contained in a given array.
- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated array using `anArray` as the source of data objects for the array.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a newly allocated array with the contents of the file specified by a given path. *(deprecated)*
