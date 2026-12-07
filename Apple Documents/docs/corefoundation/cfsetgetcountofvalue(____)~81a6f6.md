---
title: "CFSetGetCountOfValue(_:_:)"
path: /documentation/corefoundation/cfsetgetcountofvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetgetcountofvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetGetCountOfValue(_:_:)

*Function*

Returns the number of values in a set that match a given value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetGetCountOfValue(_ theSet: CFSet!, _ value: UnsafeRawPointer!) -> CFIndex
```

## Parameters

- `theSet`: The set to examine.
- `value`: The value for which to search in `theSet`. Comparisons are made using the equal callback provided when `theSet` was created. If the equal callback was `NULL`, pointer equality (in C, ==) is used.

## Return Value

The number of times `value` occurs in `theSet`. By definition, sets can not contain duplicate values, so returns `1` if `value` is contained in `theSet`, otherwise `0`.

## Discussion

This function uses the equal callback. `value` and all elements in the set must be understood by the equal callback.

## See Also

### Examining a Set

- [`CFSetContainsValue(_:_:)`](cfsetcontainsvalue(____)~7abacf.md) — Returns a Boolean that indicates whether a set contains a given value.
- [`CFSetGetCount(_:)`](cfsetgetcount(__)~1818ad.md) — Returns the number of values currently in a set.
- [`CFSetGetValue(_:_:)`](cfsetgetvalue(____)~37ea40.md) — Obtains a specified value from a set.
- [`CFSetGetValueIfPresent(_:_:_:)`](cfsetgetvalueifpresent(______)~018983.md) — Reports whether or not a value is in a set, and if it exists returns the value indirectly.
- [`CFSetGetValues(_:_:)`](cfsetgetvalues(____)~a9e350.md) — Obtains all values in a set.
