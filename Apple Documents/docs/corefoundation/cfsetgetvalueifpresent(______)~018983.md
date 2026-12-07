---
title: "CFSetGetValueIfPresent(_:_:_:)"
path: /documentation/corefoundation/cfsetgetvalueifpresent(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetgetvalueifpresent(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetGetValueIfPresent(_:_:_:)

*Function*

Reports whether or not a value is in a set, and if it exists returns the value indirectly.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetGetValueIfPresent(_ theSet: CFSet!, _ candidate: UnsafeRawPointer!, _ value: UnsafeMutablePointer<UnsafeRawPointer?>!) -> Bool
```

## Parameters

- `theSet`: The set to examine.
- `candidate`: The value for which to search in `theSet`. Comparisons are made using the equal callback provided when `theSet` was created. If the equal callback was `NULL`, pointer equality (in C, ==) is used.
- `value`: Upon return contains the matching value if it exists in `theSet`, otherwise `NULL`. If the value is a Core Foundation object, ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Return Value

`true` if `value` exists in `theSet`, otherwise `false`.

## Discussion

This function uses the equal callback. `candidate` and all elements in the set must be understood by the equal callback. Depending on the implementation of the equal callback specified when creating `theSet`, the value returned in `value` may not have the same pointer equality as `candidate`.

## See Also

### Examining a Set

- [`CFSetContainsValue(_:_:)`](cfsetcontainsvalue(____)~7abacf.md) — Returns a Boolean that indicates whether a set contains a given value.
- [`CFSetGetCount(_:)`](cfsetgetcount(__)~1818ad.md) — Returns the number of values currently in a set.
- [`CFSetGetCountOfValue(_:_:)`](cfsetgetcountofvalue(____)~81a6f6.md) — Returns the number of values in a set that match a given value.
- [`CFSetGetValue(_:_:)`](cfsetgetvalue(____)~37ea40.md) — Obtains a specified value from a set.
- [`CFSetGetValues(_:_:)`](cfsetgetvalues(____)~a9e350.md) — Obtains all values in a set.
