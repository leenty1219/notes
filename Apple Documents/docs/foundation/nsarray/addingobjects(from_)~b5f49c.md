---
title: "addingObjects(from:)"
path: /documentation/foundation/nsarray/addingobjects(from:)
url: https://developer.apple.com/documentation/foundation/nsarray/addingobjects(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addingObjects(from:)

*Instance Method*

Returns a new array that is a copy of the receiving array with the objects contained in another array added to the end.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addingObjects(from otherArray: [Any]) -> [Any]
```

## Parameters

- `otherArray`: An array.

## Return Value

A new array that is a copy of the receiving array with the objects contained in `otherArray` added to the end.

## See Also

### Related Documentation

- [`addObjects(from:)`](../nsmutablearray/addobjects(from_)~01b8a0.md) — Adds the objects contained in another given array to the end of the receiving array’s content.

### Deriving New Arrays

- [`adding(_:)`](adding(__)~2866f2.md) — Returns a new array that is a copy of the receiving array with a given object added to the end.
- [`filtered(using:)`](filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving array and returns a new array containing the objects for which the predicate returns true.
- [`subarray(with:)`](subarray(with_)~083a5b.md) — Returns a new array containing the receiving array’s elements that fall within the limits specified by a given range.
