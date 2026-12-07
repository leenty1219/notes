---
title: "CFArrayGetValues(_:_:_:)"
path: /documentation/corefoundation/cfarraygetvalues(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfarraygetvalues(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayGetValues(_:_:_:)

*Function*

Fills a buffer with values from an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArrayGetValues(_ theArray: CFArray!, _ range: CFRange, _ values: UnsafeMutablePointer<UnsafeRawPointer?>!)
```

## Parameters

- `theArray`: The array to examine.
- `range`: The range of values within `theArray` to retrieve. The range must lie within the bounds of `theArray`. The range may be empty (length `0`), in which case no values are put into the buffer `values`.
- `values`: A C array of pointer-sized values to be filled with values from `theArray`. The values in the C array are in the same order as they appear in `theArray`. If this value is not a valid pointer to a C array of at least `range.length` pointers, the behavior is undefined. If the values are Core Foundation objects, ownership follows [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Examining an Array

- [`CFArrayBSearchValues(_:_:_:_:_:)`](cfarraybsearchvalues(__________)~85161f.md) — Searches an array for a value using a binary search algorithm.
- [`CFArrayContainsValue(_:_:_:)`](cfarraycontainsvalue(______)~a76046.md) — Reports whether or not a value is in an array.
- [`CFArrayGetCount(_:)`](cfarraygetcount(__)~3dd5f6.md) — Returns the number of values currently in an array.
- [`CFArrayGetCountOfValue(_:_:_:)`](cfarraygetcountofvalue(______)~e948c8.md) — Counts the number of times a given value occurs in an array.
- [`CFArrayGetFirstIndexOfValue(_:_:_:)`](cfarraygetfirstindexofvalue(______)~c4682f.md) — Searches an array forward for a value.
- [`CFArrayGetLastIndexOfValue(_:_:_:)`](cfarraygetlastindexofvalue(______)~903bd5.md) — Searches an array backward for a value.
- [`CFArrayGetValueAtIndex(_:_:)`](cfarraygetvalueatindex(____)~f43f95.md) — Retrieves a value at a given index.
