---
title: "CFArrayRemoveValueAtIndex(_:_:)"
path: /documentation/corefoundation/cfarrayremovevalueatindex(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfarrayremovevalueatindex(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayRemoveValueAtIndex(_:_:)

*Function*

Removes the value at a given index from an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArrayRemoveValueAtIndex(_ theArray: CFMutableArray!, _ idx: CFIndex)
```

## Parameters

- `theArray`: The array from which the value is removed.
- `idx`: The index of the value to remove. The index must be in the range 0 to N-1 inclusive, where N is the count of `theArray` before the operation.

## Discussion

All values in `theArray` with indices larger than `idx` have their indices decreased by one.

## See Also

### CFMutableArray Miscellaneous Functions

- [`CFArrayAppendArray(_:_:_:)`](cfarrayappendarray(______)~0fe69a.md) — Adds the values from one array to another array.
- [`CFArrayAppendValue(_:_:)`](cfarrayappendvalue(____)~022786.md) — Adds a value to an array giving it the new largest index.
- [`CFArrayCreateMutable(_:_:_:)`](cfarraycreatemutable(______)~167de6.md) — Creates a new empty mutable array.
- [`CFArrayCreateMutableCopy(_:_:_:)`](cfarraycreatemutablecopy(______)~ec4bdf.md) — Creates a new mutable array with the values from another array.
- [`CFArrayExchangeValuesAtIndices(_:_:_:)`](cfarrayexchangevaluesatindices(______)~0dd92e.md) — Exchanges the values at two indices of an array.
- [`CFArrayInsertValueAtIndex(_:_:_:)`](cfarrayinsertvalueatindex(______)~5526c2.md) — Inserts a value into an array at a given index.
- [`CFArrayRemoveAllValues(_:)`](cfarrayremoveallvalues(__)~a6b7a4.md) — Removes all the values from an array, making it empty.
- [`CFArrayReplaceValues(_:_:_:_:)`](cfarrayreplacevalues(________)~ce1ed0.md) — Replaces a range of values in an array.
- [`CFArraySetValueAtIndex(_:_:_:)`](cfarraysetvalueatindex(______)~1884c0.md) — Changes the value at a given index in an array.
- [`CFArraySortValues(_:_:_:_:)`](cfarraysortvalues(________)~0680b5.md) — Sorts the values in an array using a given comparison function.
