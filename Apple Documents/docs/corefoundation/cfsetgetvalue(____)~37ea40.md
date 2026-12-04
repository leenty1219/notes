---
title: "CFSetGetValue(_:_:)"
path: /documentation/corefoundation/cfsetgetvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetgetvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetGetValue(_:_:)

*Function*

Obtains a specified value from a set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetGetValue(_ theSet: CFSet!, _ value: UnsafeRawPointer!) -> UnsafeRawPointer!
```

## Parameters

- `theSet`: The set to examine.
- `value`: The value for which to search in `theSet`. Comparisons are made using the equal callback provided when `theSet` was created. If the equal callback was `NULL`, pointer equality (in C, ==) is used.

## Return Value

A pointer to the requested value, or `NULL` if the value is not in `theSet`. If the value is a Core Foundation object, Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

Since this function uses the equal callback, `value` all elements in the set must be understood by the equal callback. Depending on the implementation of the equal callback specified when creating `theSet`, the value returned may not have the same pointer equality as `value`.

## See Also

### Examining a Set

- [`CFSetContainsValue(_:_:)`](cfsetcontainsvalue(____)~7abacf.md) — Returns a Boolean that indicates whether a set contains a given value.
- [`CFSetGetCount(_:)`](cfsetgetcount(__)~1818ad.md) — Returns the number of values currently in a set.
- [`CFSetGetCountOfValue(_:_:)`](cfsetgetcountofvalue(____)~81a6f6.md) — Returns the number of values in a set that match a given value.
- [`CFSetGetValueIfPresent(_:_:_:)`](cfsetgetvalueifpresent(______)~018983.md) — Reports whether or not a value is in a set, and if it exists returns the value indirectly.
- [`CFSetGetValues(_:_:)`](cfsetgetvalues(____)~a9e350.md) — Obtains all values in a set.
