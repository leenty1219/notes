---
title: "init(array:)"
path: /documentation/foundation/nsarray/init(array:)-o72h
url: https://developer.apple.com/documentation/foundation/nsarray/init(array:)-o72h
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(array:)

*Initializer*

Initializes a newly allocated array by placing in it the objects contained in a given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(array: [Any])
```

## Parameters

- `array`: An array.

## Return Value

An array initialized to contain the objects in `anArray`. The returned object might be different than the original receiver.

## Discussion

After an immutable array has been initialized in this way, it cannot be modified.

## See Also

### Related Documentation

- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns an array containing a given object.

### Initializing an Array

- [`init()`](init().md) — Initializes a newly allocated array.
- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated array using `anArray` as the source of data objects for the array.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a newly allocated array with the contents of the file specified by a given path. *(deprecated)*
- [`init(objects:count:)`](init(objects_count_)-5odxv~ae80d8.md) — Initializes a newly allocated array to include a given number of objects from a given C array.
