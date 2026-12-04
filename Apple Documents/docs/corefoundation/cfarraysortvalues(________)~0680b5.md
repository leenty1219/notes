---
title: "CFArraySortValues(_:_:_:_:)"
path: /documentation/corefoundation/cfarraysortvalues(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfarraysortvalues(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArraySortValues(_:_:_:_:)

*Function*

Sorts the values in an array using a given comparison function.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArraySortValues(_ theArray: CFMutableArray!, _ range: CFRange, _ comparator: CFComparatorFunction!, _ context: UnsafeMutableRawPointer!)
```

## Parameters

- `theArray`: The array whose values are sorted.
- `range`: The range of values within `theArray` to sort. The range location or end point (defined by the location plus length minus 1) must not lie outside the index space of `theArray` (`0` to `N-1` inclusive, where `N` is the count of `theArray`). The range length must not be negative. The range may be empty (length 0).
- `comparator`: The function with the comparator function type signature that is used in the sort operation to compare the values in `theArray`. If this parameter is not a pointer to a function of the correct prototype, the behavior is undefined. If there are values in `theArray` that the `comparator` function does not expect or cannot properly compare, the behavior is undefined. The values in the range are sorted from least to greatest according to this function.
- `context`: A pointer-sized program-defined value, which is passed as the third parameter to the `comparator` function, but is otherwise unused by this function. If the context is not what is expected by the `comparator` function, the behavior is undefined.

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
- [`CFArraySetValueAtIndex(_:_:_:)`](cfarraysetvalueatindex(______)~1884c0.md) — Changes the value at a given index in an array.
