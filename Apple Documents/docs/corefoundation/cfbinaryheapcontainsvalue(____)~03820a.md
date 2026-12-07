---
title: "CFBinaryHeapContainsValue(_:_:)"
path: /documentation/corefoundation/cfbinaryheapcontainsvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbinaryheapcontainsvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBinaryHeapContainsValue(_:_:)

*Function*

Returns whether a given value is in a binary heap.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBinaryHeapContainsValue(_ heap: CFBinaryHeap!, _ value: UnsafeRawPointer!) -> Bool
```

## Parameters

- `heap`: The binary heap to search.
- `value`: The value for which to find matches in the binary heap. The compare callback provided in the [`CFBinaryHeapCallBacks`](cfbinaryheapcallbacks.md) structure when the binary heap was created is used to compare values. If `value`, or any of the values in the binary heap, are not understood by the compare callback, the behavior is undefined.

## Return Value

`true` if `value` is a member of `heap`, `false` otherwise.

## See Also

### CFBinaryHeap Miscellaneous Functions

- [`CFBinaryHeapAddValue(_:_:)`](cfbinaryheapaddvalue(____)~5349d2.md) — Adds a value to a binary heap.
- [`CFBinaryHeapApplyFunction(_:_:_:)`](cfbinaryheapapplyfunction(______)~ab9e7b.md) — Iteratively applies a function to all the values in a binary heap.
- [`CFBinaryHeapCreate(_:_:_:_:)`](cfbinaryheapcreate(________)~a4db2f.md) — Creates a new mutable or fixed-mutable binary heap.
- [`CFBinaryHeapCreateCopy(_:_:_:)`](cfbinaryheapcreatecopy(______)~4e8dbf.md) — Creates a new mutable or fixed-mutable binary heap with the values from a pre-existing binary heap.
- [`CFBinaryHeapGetCount(_:)`](cfbinaryheapgetcount(__)~fc5a72.md) — Returns the number of values currently in a binary heap.
- [`CFBinaryHeapGetCountOfValue(_:_:)`](cfbinaryheapgetcountofvalue(____)~2c1f52.md) — Counts the number of times a given value occurs in a binary heap.
- [`CFBinaryHeapGetMinimum(_:)`](cfbinaryheapgetminimum(__)~a600fd.md) — Returns the minimum value in a binary heap.
- [`CFBinaryHeapGetMinimumIfPresent(_:_:)`](cfbinaryheapgetminimumifpresent(____)~433ed1.md) — Returns the minimum value in a binary heap, if present.
- [`CFBinaryHeapGetTypeID()`](cfbinaryheapgettypeid().md) — Returns the type identifier of the `CFBinaryHeap` opaque type.
- [`CFBinaryHeapGetValues(_:_:)`](cfbinaryheapgetvalues(____)~e78767.md) — Copies all the values from a binary heap into a sorted C array.
- [`CFBinaryHeapRemoveAllValues(_:)`](cfbinaryheapremoveallvalues(__)~884db7.md) — Removes all values from a binary heap, making it empty.
- [`CFBinaryHeapRemoveMinimumValue(_:)`](cfbinaryheapremoveminimumvalue(__)~143b1a.md) — Removes the minimum value from a binary heap.
