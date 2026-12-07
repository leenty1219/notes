---
title: "CFArrayGetCount(_:)"
path: /documentation/corefoundation/cfarraygetcount(_:)
url: https://developer.apple.com/documentation/corefoundation/cfarraygetcount(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayGetCount(_:)

*Function*

Returns the number of values currently in an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArrayGetCount(_ theArray: CFArray!) -> CFIndex
```

## Parameters

- `theArray`: The array to examine.

## Return Value

The number of values in `theArray`.

## See Also

### Examining an Array

- [`CFArrayBSearchValues(_:_:_:_:_:)`](cfarraybsearchvalues(__________)~85161f.md) — Searches an array for a value using a binary search algorithm.
- [`CFArrayContainsValue(_:_:_:)`](cfarraycontainsvalue(______)~a76046.md) — Reports whether or not a value is in an array.
- [`CFArrayGetCountOfValue(_:_:_:)`](cfarraygetcountofvalue(______)~e948c8.md) — Counts the number of times a given value occurs in an array.
- [`CFArrayGetFirstIndexOfValue(_:_:_:)`](cfarraygetfirstindexofvalue(______)~c4682f.md) — Searches an array forward for a value.
- [`CFArrayGetLastIndexOfValue(_:_:_:)`](cfarraygetlastindexofvalue(______)~903bd5.md) — Searches an array backward for a value.
- [`CFArrayGetValues(_:_:_:)`](cfarraygetvalues(______)~7613ed.md) — Fills a buffer with values from an array.
- [`CFArrayGetValueAtIndex(_:_:)`](cfarraygetvalueatindex(____)~f43f95.md) — Retrieves a value at a given index.
