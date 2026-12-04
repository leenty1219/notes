---
title: "CFArraySetValueAtIndex(_:_:_:)"
path: /documentation/corefoundation/cfarraysetvalueatindex(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfarraysetvalueatindex(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArraySetValueAtIndex(_:_:_:)

*Function*

Changes the value at a given index in an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArraySetValueAtIndex(_ theArray: CFMutableArray!, _ idx: CFIndex, _ value: UnsafeRawPointer!)
```

## Parameters

- `theArray`: The array in which the value is to be changed.
- `idx`: The index at which to set the new value. The value must not lie outside the index space of `theArray` (`0` to `N-1` inclusive, where `N` is the count of the array before the operation).
- `value`: The value to set in `theArray`. The value is retained by `theArray` using the retain callback provided when `theArray` was created and the previous value at `idx` is released. If the value is not of the type expected by the retain callback, the behavior is undefined. The indices of other values are not affected.

## See Also

### CFMutableArray Miscellaneous Functions

- [`CFArrayAppendArray(_:_:_:)`](cfarrayappendarray(______)~0fe69a.md) — Adds the values from one array to another array.
- [`CFArrayAppendValue(_:_:)`](cfarrayappendvalue(____)~022786.md) — Adds a value to an array giving it the new largest index.
- [`CFArrayCreateMutable(_:_:_:)`](cfarraycreatemutable(______)~167de6.md) — Creates a new empty mutable array.
- [`CFArrayCreateMutableCopy(_:_:_:)`](cfarraycreatemutablecopy(______)~ec4bdf.md) — Creates a new mutable array with the values from another array.
- [`CFArrayExchangeValuesAtIndices(_:_:_:)`](cfarrayexchangevaluesatindices(______)~0dd92e.md) — Exchanges the values at two indices of an array.
- [`CFArrayInsertValueAtIndex(_:_:_:)`](cfarrayinsertvalueatindex(______)~5526c2.md) — Inserts a value into an array at a given index.
- [`CFArrayRemoveAllValues(_:)`](cfarrayremoveallvalues(__)~a6b7a4.md) — Removes all the values from an array, making it empty.
- [`CFArrayRemoveValueAtIndex(_:_:)`](cfarrayremovevalueatindex(____)~966cf8.md) — Removes the value at a given index from an array.
- [`CFArrayReplaceValues(_:_:_:_:)`](cfarrayreplacevalues(________)~ce1ed0.md) — Replaces a range of values in an array.
- [`CFArraySortValues(_:_:_:_:)`](cfarraysortvalues(________)~0680b5.md) — Sorts the values in an array using a given comparison function.
