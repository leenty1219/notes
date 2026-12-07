---
title: "initWithObjects:"
path: /documentation/foundation/nsarray/initwithobjects:
url: https://developer.apple.com/documentation/foundation/nsarray/initwithobjects:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# initWithObjects:

*Instance Method*

Initializes a newly allocated array by placing in it the objects in the argument list.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (instancetype) initWithObjects:(ObjectType) firstObj;
```

## Parameters

- `firstObj`: The first object for the array.

## Return Value

An array initialized to include the objects in the argument list. The returned object might be different than the original receiver.

## Discussion

Pass comma-separated list of trailing variadic arguments as additional objects, ending with `nil`.

After an immutable array has been initialized in this way, it can’t be modified.

This method is a designated initializer.

## See Also

### Related Documentation

- [`arrayWithObjects:`](arraywithobjects_~1be4fb.md) — Creates and returns an array containing the objects in the argument list.

### Initializing an Array

- [`init()`](init().md) — Initializes a newly allocated array.
- [`init(array:)`](init(array_)-o72h~5ad643.md) — Initializes a newly allocated array by placing in it the objects contained in a given array.
- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated array using `anArray` as the source of data objects for the array.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a newly allocated array with the contents of the file specified by a given path. *(deprecated)*
- [`init(objects:count:)`](init(objects_count_)-5odxv~ae80d8.md) — Initializes a newly allocated array to include a given number of objects from a given C array.
