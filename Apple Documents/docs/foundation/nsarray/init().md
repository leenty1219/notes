---
title: "init()"
path: /documentation/foundation/nsarray/init()
url: https://developer.apple.com/documentation/foundation/nsarray/init()
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init()

*Initializer*

Initializes a newly allocated array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init()
```

## Return Value

An array.

## Discussion

After an immutable array has been initialized in this way, it cannot be modified.

This method is a designated initializer.

## See Also

### Initializing an Array

- [`init(array:)`](init(array_)-o72h~5ad643.md) — Initializes a newly allocated array by placing in it the objects contained in a given array.
- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated array using `anArray` as the source of data objects for the array.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a newly allocated array with the contents of the file specified by a given path. *(deprecated)*
- [`init(objects:count:)`](init(objects_count_)-5odxv~ae80d8.md) — Initializes a newly allocated array to include a given number of objects from a given C array.
