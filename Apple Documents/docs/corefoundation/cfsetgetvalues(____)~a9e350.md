---
title: "CFSetGetValues(_:_:)"
path: /documentation/corefoundation/cfsetgetvalues(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetgetvalues(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetGetValues(_:_:)

*Function*

Obtains all values in a set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetGetValues(_ theSet: CFSet!, _ values: UnsafeMutablePointer<UnsafeRawPointer?>!)
```

## Parameters

- `theSet`: The set to examine.
- `values`: A C array of pointer-sized values to be filled with values from `theSet`. The value must be a valid C array of the appropriate type and of a size at least equal to the count of `theSet`). If the values are Core Foundation objects, ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Examining a Set

- [`CFSetContainsValue(_:_:)`](cfsetcontainsvalue(____)~7abacf.md) — Returns a Boolean that indicates whether a set contains a given value.
- [`CFSetGetCount(_:)`](cfsetgetcount(__)~1818ad.md) — Returns the number of values currently in a set.
- [`CFSetGetCountOfValue(_:_:)`](cfsetgetcountofvalue(____)~81a6f6.md) — Returns the number of values in a set that match a given value.
- [`CFSetGetValue(_:_:)`](cfsetgetvalue(____)~37ea40.md) — Obtains a specified value from a set.
- [`CFSetGetValueIfPresent(_:_:_:)`](cfsetgetvalueifpresent(______)~018983.md) — Reports whether or not a value is in a set, and if it exists returns the value indirectly.
