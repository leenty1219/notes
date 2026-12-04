---
title: "init(array:copyItems:)"
path: /documentation/foundation/nsarray/init(array:copyitems:)
url: https://developer.apple.com/documentation/foundation/nsarray/init(array:copyitems:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(array:copyItems:)

*Initializer*

Initializes a newly allocated array using `anArray` as the source of data objects for the array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(array: [Any], copyItems flag: Bool)
```

## Parameters

- `array`: An array containing the objects with which to initialize the new array.
- `flag`: If [`true`](../../swift/true.md), each object in `array` receives a [`copyWithZone:`](../../objectivec/nsobject-swift.class/copywithzone_~ba1423.md) message to create a copy of the object—objects must conform to the `NSCopying` protocol. In a managed memory environment, this is instead of the `retain` message the object would otherwise receive. The object copy is then added to the returned array.

  If [`false`](../../swift/false.md), then in a managed memory environment each object in `array` simply receives a `retain` message when it is added to the returned array.

## Return Value

An array initialized to contain the objects—or if `flag` is [`true`](../../swift/true.md), copies of the objects—in `array`. The returned object might be different than the original receiver.

## Discussion

After an immutable array has been initialized in this way, it cannot be modified.

The [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md) method performs a shallow copy. If you have a collection of arbitrary depth, passing [`true`](../../swift/true.md) for the `flag` parameter will perform an immutable copy of the first level below the surface. If you pass [`false`](../../swift/false.md) the mutability of the first level is unaffected. In either case, the mutability of all deeper levels is unaffected.

## See Also

### Related Documentation

- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns an array containing a given object.

### Initializing an Array

- [`init()`](init().md) — Initializes a newly allocated array.
- [`init(array:)`](init(array_)-o72h~5ad643.md) — Initializes a newly allocated array by placing in it the objects contained in a given array.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a newly allocated array with the contents of the file specified by a given path. *(deprecated)*
- [`init(objects:count:)`](init(objects_count_)-5odxv~ae80d8.md) — Initializes a newly allocated array to include a given number of objects from a given C array.
