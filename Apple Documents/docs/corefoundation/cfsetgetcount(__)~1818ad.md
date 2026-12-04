---
title: "CFSetGetCount(_:)"
path: /documentation/corefoundation/cfsetgetcount(_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetgetcount(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetGetCount(_:)

*Function*

Returns the number of values currently in a set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetGetCount(_ theSet: CFSet!) -> CFIndex
```

## Parameters

- `theSet`: The set to examine.

## Return Value

The number of values in `theSet`.

## See Also

### Examining a Set

- [`CFSetContainsValue(_:_:)`](cfsetcontainsvalue(____)~7abacf.md) — Returns a Boolean that indicates whether a set contains a given value.
- [`CFSetGetCountOfValue(_:_:)`](cfsetgetcountofvalue(____)~81a6f6.md) — Returns the number of values in a set that match a given value.
- [`CFSetGetValue(_:_:)`](cfsetgetvalue(____)~37ea40.md) — Obtains a specified value from a set.
- [`CFSetGetValueIfPresent(_:_:_:)`](cfsetgetvalueifpresent(______)~018983.md) — Reports whether or not a value is in a set, and if it exists returns the value indirectly.
- [`CFSetGetValues(_:_:)`](cfsetgetvalues(____)~a9e350.md) — Obtains all values in a set.
