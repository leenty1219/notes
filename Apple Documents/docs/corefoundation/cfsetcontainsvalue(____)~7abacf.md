---
title: "CFSetContainsValue(_:_:)"
path: /documentation/corefoundation/cfsetcontainsvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetcontainsvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetContainsValue(_:_:)

*Function*

Returns a Boolean that indicates whether a set contains a given value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetContainsValue(_ theSet: CFSet!, _ value: UnsafeRawPointer!) -> Bool
```

## Parameters

- `theSet`: The set to search.
- `value`: The value to match in `theSet`. Comparisons are made using the equal callback provided when `theSet` was created. If the equal callback was `NULL`, pointer equality (in C, ==) is used.

## Return Value

`true` if `value` is contained in `theSet`, otherwise `false`.

## Discussion

This function uses the equal callback. `value` and all elements in the set must be understood by the equal callback.

## See Also

### Examining a Set

- [`CFSetGetCount(_:)`](cfsetgetcount(__)~1818ad.md) — Returns the number of values currently in a set.
- [`CFSetGetCountOfValue(_:_:)`](cfsetgetcountofvalue(____)~81a6f6.md) — Returns the number of values in a set that match a given value.
- [`CFSetGetValue(_:_:)`](cfsetgetvalue(____)~37ea40.md) — Obtains a specified value from a set.
- [`CFSetGetValueIfPresent(_:_:_:)`](cfsetgetvalueifpresent(______)~018983.md) — Reports whether or not a value is in a set, and if it exists returns the value indirectly.
- [`CFSetGetValues(_:_:)`](cfsetgetvalues(____)~a9e350.md) — Obtains all values in a set.
