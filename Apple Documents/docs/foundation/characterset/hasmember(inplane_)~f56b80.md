---
title: "hasMember(inPlane:)"
path: /documentation/foundation/characterset/hasmember(inplane:)
url: https://developer.apple.com/documentation/foundation/characterset/hasmember(inplane:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hasMember(inPlane:)

*Instance Method*

Returns true if the `CharacterSet` has a member in the specified plane.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func hasMember(inPlane plane: UInt8) -> Bool
```

## Discussion

This method makes it easier to find the plane containing the members of the current character set. The Basic Multilingual Plane (BMP) is plane 0.

## See Also

### Combining Character Sets

- [`formIntersection(_:)`](formintersection(__)~55c8a2.md) — Sets the value to an intersection of the `CharacterSet` with another `CharacterSet`.
- [`formSymmetricDifference(_:)`](formsymmetricdifference(__)~30d3a2.md) — Sets the value to an exclusive or of the `CharacterSet` with another `CharacterSet`.
- [`formUnion(_:)`](formunion(__)~9e2b1c.md) — Sets the value to a union of the `CharacterSet` with another `CharacterSet`.
- [`insert(charactersIn:)`](insert(charactersin_)-2syuj~ccbad6.md) — Insert the values from the specified string into the `CharacterSet`.
- [`intersection(_:)`](intersection(__)~702b8e.md) — Returns an intersection of the `CharacterSet` with another `CharacterSet`.
- [`invert()`](invert().md) — Invert the contents of the `CharacterSet`.
- [`isSuperset(of:)`](issuperset(of_)~7a36f8.md) — Returns true if `self` is a superset of `other`.
- [`remove(charactersIn:)`](remove(charactersin_)-3sayw~9fa525.md) — Remove the values from the specified string from the `CharacterSet`.
- [`subtracting(_:)`](subtracting(__)~16d7a3.md) — Returns a `CharacterSet` created by removing elements in `other` from `self`.
- [`symmetricDifference(_:)`](symmetricdifference(__)~01860a.md) — Returns an exclusive or of the `CharacterSet` with another `CharacterSet`.
- [`union(_:)`](union(__)~601923.md) — Returns a union of the `CharacterSet` with another `CharacterSet`.
