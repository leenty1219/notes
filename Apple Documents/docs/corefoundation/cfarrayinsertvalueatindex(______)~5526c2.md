---
title: "CFArrayInsertValueAtIndex(_:_:_:)"
path: /documentation/corefoundation/cfarrayinsertvalueatindex(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfarrayinsertvalueatindex(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayInsertValueAtIndex(_:_:_:)

*Function*

Inserts a value into an array at a given index.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArrayInsertValueAtIndex(_ theArray: CFMutableArray!, _ idx: CFIndex, _ value: UnsafeRawPointer!)
```

## Parameters

- `theArray`: The array into which `value` is inserted. If `theArray` is a fixed-capacity array and it is full before this operation, the behavior is undefined.
- `idx`: The index at which to insert `value`. The index must be in the range `0` to `N` inclusive, where `N` is the count of `theArray` before the operation. If the index is the same as the count of `theArray`, this function has the same effect as [`CFArrayAppendValue(_:_:)`](cfarrayappendvalue(____)~022786.md).
- `value`: The value to insert into `theArray`. The value is retained by `theArray` using the retain callback provided when `theArray` was created. If `value` is not of the type expected by the retain callback, the behavior is undefined.

## Discussion

The `value` parameter is assigned to the index `idx`, and all values in `theArray` with equal and larger indices have their indices increased by one.

## See Also

### CFMutableArray Miscellaneous Functions

- [`CFArrayAppendArray(_:_:_:)`](cfarrayappendarray(______)~0fe69a.md) — Adds the values from one array to another array.
- [`CFArrayAppendValue(_:_:)`](cfarrayappendvalue(____)~022786.md) — Adds a value to an array giving it the new largest index.
- [`CFArrayCreateMutable(_:_:_:)`](cfarraycreatemutable(______)~167de6.md) — Creates a new empty mutable array.
- [`CFArrayCreateMutableCopy(_:_:_:)`](cfarraycreatemutablecopy(______)~ec4bdf.md) — Creates a new mutable array with the values from another array.
- [`CFArrayExchangeValuesAtIndices(_:_:_:)`](cfarrayexchangevaluesatindices(______)~0dd92e.md) — Exchanges the values at two indices of an array.
- [`CFArrayRemoveAllValues(_:)`](cfarrayremoveallvalues(__)~a6b7a4.md) — Removes all the values from an array, making it empty.
- [`CFArrayRemoveValueAtIndex(_:_:)`](cfarrayremovevalueatindex(____)~966cf8.md) — Removes the value at a given index from an array.
- [`CFArrayReplaceValues(_:_:_:_:)`](cfarrayreplacevalues(________)~ce1ed0.md) — Replaces a range of values in an array.
- [`CFArraySetValueAtIndex(_:_:_:)`](cfarraysetvalueatindex(______)~1884c0.md) — Changes the value at a given index in an array.
- [`CFArraySortValues(_:_:_:_:)`](cfarraysortvalues(________)~0680b5.md) — Sorts the values in an array using a given comparison function.
