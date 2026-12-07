---
title: "contains(_:)"
path: /documentation/foundation/nsset/contains(_:)
url: https://developer.apple.com/documentation/foundation/nsset/contains(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:)

*Instance Method*

Returns a Boolean value that indicates whether a given object is present in the set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ anObject: Any) -> Bool
```

## Parameters

- `anObject`: An object to look for in the set.

## Return Value

[`true`](../../swift/true.md) if `anObject` is present in the set, otherwise [`false`](../../swift/false.md).

## Discussion

Each element of the set is checked for equality with `anObject` until a match is found or the end of the set is reached.  Objects are considered equal if [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) returns [`true`](../../swift/true.md).

## See Also

### Accessing Set Members

- [`allObjects`](allobjects.md) — An array containing the set’s members, or an empty array if the set has no members.
- [`anyObject()`](anyobject().md) — Returns one of the objects in the set, or `nil` if the set contains no objects.
- [`filtered(using:)`](filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving set and returns a new set containing the objects for which the predicate returns true.
- [`member(_:)`](member(__)~8c1c2e.md) — Determines whether a given object is present in the set, and returns that object if it is.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the set.
- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given block using each object in the set.
- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given block using each object in the set, using the specified enumeration options.
- [`objects(passingTest:)`](objects(passingtest_)~130ef0.md) — Returns a set of objects that pass a test in a given block.
- [`objects(options:passingTest:)`](objects(options_passingtest_)~efc707.md) — Returns a set of objects that pass a test in a given block, using the specified enumeration options.
