---
title: "CFBinaryHeapGetMinimumIfPresent(_:_:)"
path: /documentation/corefoundation/cfbinaryheapgetminimumifpresent(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbinaryheapgetminimumifpresent(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBinaryHeapGetMinimumIfPresent(_:_:)

*Function*

Returns the minimum value in a binary heap, if present.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBinaryHeapGetMinimumIfPresent(_ heap: CFBinaryHeap!, _ value: UnsafeMutablePointer<UnsafeRawPointer?>!) -> Bool
```

## Parameters

- `heap`: The binary heap to use.
- `value`: On return, the minimum value in `heap` as determined by the binary heap’s compare callback. If `heap` contains several equal minimum values, any one may be returned. If the value is a Core Foundation object, ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Return Value

`true` if a minimum value exists in `heap`, `false` otherwise. `false` is returned only if `heap` is empty.

## See Also

### CFBinaryHeap Miscellaneous Functions

- [`CFBinaryHeapAddValue(_:_:)`](cfbinaryheapaddvalue(____)~5349d2.md) — Adds a value to a binary heap.
- [`CFBinaryHeapApplyFunction(_:_:_:)`](cfbinaryheapapplyfunction(______)~ab9e7b.md) — Iteratively applies a function to all the values in a binary heap.
- [`CFBinaryHeapContainsValue(_:_:)`](cfbinaryheapcontainsvalue(____)~03820a.md) — Returns whether a given value is in a binary heap.
- [`CFBinaryHeapCreate(_:_:_:_:)`](cfbinaryheapcreate(________)~a4db2f.md) — Creates a new mutable or fixed-mutable binary heap.
- [`CFBinaryHeapCreateCopy(_:_:_:)`](cfbinaryheapcreatecopy(______)~4e8dbf.md) — Creates a new mutable or fixed-mutable binary heap with the values from a pre-existing binary heap.
- [`CFBinaryHeapGetCount(_:)`](cfbinaryheapgetcount(__)~fc5a72.md) — Returns the number of values currently in a binary heap.
- [`CFBinaryHeapGetCountOfValue(_:_:)`](cfbinaryheapgetcountofvalue(____)~2c1f52.md) — Counts the number of times a given value occurs in a binary heap.
- [`CFBinaryHeapGetMinimum(_:)`](cfbinaryheapgetminimum(__)~a600fd.md) — Returns the minimum value in a binary heap.
- [`CFBinaryHeapGetTypeID()`](cfbinaryheapgettypeid().md) — Returns the type identifier of the `CFBinaryHeap` opaque type.
- [`CFBinaryHeapGetValues(_:_:)`](cfbinaryheapgetvalues(____)~e78767.md) — Copies all the values from a binary heap into a sorted C array.
- [`CFBinaryHeapRemoveAllValues(_:)`](cfbinaryheapremoveallvalues(__)~884db7.md) — Removes all values from a binary heap, making it empty.
- [`CFBinaryHeapRemoveMinimumValue(_:)`](cfbinaryheapremoveminimumvalue(__)~143b1a.md) — Removes the minimum value from a binary heap.
