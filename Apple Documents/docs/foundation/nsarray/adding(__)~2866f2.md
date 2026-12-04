---
title: "adding(_:)"
path: /documentation/foundation/nsarray/adding(_:)
url: https://developer.apple.com/documentation/foundation/nsarray/adding(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# adding(_:)

*Instance Method*

Returns a new array that is a copy of the receiving array with a given object added to the end.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func adding(_ anObject: Any) -> [Any]
```

## Parameters

- `anObject`: An object.

## Return Value

A new array that is a copy of the receiving array with `anObject` added to the end.

## Discussion

If `anObject` is `nil`, an `NSInvalidArgumentException` is raised.

## See Also

### Related Documentation

- [`add(_:)`](../nsmutablearray/add(__)~29d7c7.md) — Inserts a given object at the end of the array.

### Deriving New Arrays

- [`addingObjects(from:)`](addingobjects(from_)~b5f49c.md) — Returns a new array that is a copy of the receiving array with the objects contained in another array added to the end.
- [`filtered(using:)`](filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving array and returns a new array containing the objects for which the predicate returns true.
- [`subarray(with:)`](subarray(with_)~083a5b.md) — Returns a new array containing the receiving array’s elements that fall within the limits specified by a given range.
