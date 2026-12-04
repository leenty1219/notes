---
title: "compare"
path: /documentation/corefoundation/cfbinaryheapcallbacks/compare
url: https://developer.apple.com/documentation/corefoundation/cfbinaryheapcallbacks/compare
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# compare

*Instance Property*

The callback used to compare values in the binary heap in some operations. This field cannot be `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var compare: ((UnsafeRawPointer?, UnsafeRawPointer?, UnsafeMutableRawPointer?) -> CFComparisonResult)!
```

## Parameters

- `ptr1`: First value to compare.
- `ptr2`: Second value to compare.
- `info`: Not used. Should always be `NULL`.

## Return Value

[`CFComparisonResult.compareLessThan`](../cfcomparisonresult/comparelessthan.md) if `ptr1` is less than `ptr2`, [`CFComparisonResult.compareEqualTo`](../cfcomparisonresult/compareequalto.md) if `ptr1` and `ptr2` are equal, or [`CFComparisonResult.compareGreaterThan`](../cfcomparisonresult/comparegreaterthan.md) if `ptr1` is greater than `ptr2`.

## See Also

### Callbacks

- [`CFBinaryHeapApplierFunction`](../cfbinaryheapapplierfunction.md) — Callback function used to apply a function to all members of a binary heap.
- [`copyDescription`](copydescription.md) — Callback function used to get a description of a value in a binary heap.
- [`release`](release.md) — Callback function used to release a value before it is removed from a binary heap.
- [`retain`](retain.md) — Callback function used to retain a value being added to a binary heap.
- [`version`](version.md) — The version number of the structure type being passed in as a parameter to the `CFBinaryHeap` creation functions. This structure is version `0`.
