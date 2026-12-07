---
title: "CFArrayGetCountOfValue(_:_:_:)"
path: /documentation/corefoundation/cfarraygetcountofvalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfarraygetcountofvalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayGetCountOfValue(_:_:_:)

*Function*

Counts the number of times a given value occurs in an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArrayGetCountOfValue(_ theArray: CFArray!, _ range: CFRange, _ value: UnsafeRawPointer!) -> CFIndex
```

## Parameters

- `theArray`: The array to examine.
- `range`: The range within `theArray` to search. The range must lie within the bounds of `theArray`). The range may be empty (length `0`).
- `value`: The value for which to find matches in `theArray`. The equal callback provided when `theArray` was created is used to compare. If the equal callback was `NULL`, pointer equality (in C, `==`) is used. If `value`, or any other value in `theArray`, is not understood by the equal callback, the behavior is undefined.

## Return Value

The number of times `value` occurs in `theArray`, within the specified range.

## See Also

### Examining an Array

- [`CFArrayBSearchValues(_:_:_:_:_:)`](cfarraybsearchvalues(__________)~85161f.md) — Searches an array for a value using a binary search algorithm.
- [`CFArrayContainsValue(_:_:_:)`](cfarraycontainsvalue(______)~a76046.md) — Reports whether or not a value is in an array.
- [`CFArrayGetCount(_:)`](cfarraygetcount(__)~3dd5f6.md) — Returns the number of values currently in an array.
- [`CFArrayGetFirstIndexOfValue(_:_:_:)`](cfarraygetfirstindexofvalue(______)~c4682f.md) — Searches an array forward for a value.
- [`CFArrayGetLastIndexOfValue(_:_:_:)`](cfarraygetlastindexofvalue(______)~903bd5.md) — Searches an array backward for a value.
- [`CFArrayGetValues(_:_:_:)`](cfarraygetvalues(______)~7613ed.md) — Fills a buffer with values from an array.
- [`CFArrayGetValueAtIndex(_:_:)`](cfarraygetvalueatindex(____)~f43f95.md) — Retrieves a value at a given index.
