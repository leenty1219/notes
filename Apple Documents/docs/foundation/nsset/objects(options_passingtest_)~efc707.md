---
title: "objects(options:passingTest:)"
path: /documentation/foundation/nsset/objects(options:passingtest:)
url: https://developer.apple.com/documentation/foundation/nsset/objects(options:passingtest:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objects(options:passingTest:)

*Instance Method*

Returns a set of objects that pass a test in a given block, using the specified enumeration options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objects(options opts: NSEnumerationOptions = [], passingTest predicate: (Any, UnsafeMutablePointer<ObjCBool>) -> Bool) -> Set<AnyHashable>
```

## Parameters

- `opts`: A bitmask that specifies the options for the enumeration.
- `predicate`: The block to apply to elements in the set.

  The block takes two arguments:

  - **obj**: The element in the set.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further processing of the set. The `stop` argument is an out-only argument. You should only ever set this Boolean to [`true`](../../swift/true.md) within the block.

  The block returns a Boolean value that indicates whether `obj` passed the test.

## Return Value

An [`NSSet`](../nsset.md) containing objects that pass the test.

## See Also

### Accessing Set Members

- [`allObjects`](allobjects.md) — An array containing the set’s members, or an empty array if the set has no members.
- [`anyObject()`](anyobject().md) — Returns one of the objects in the set, or `nil` if the set contains no objects.
- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the set.
- [`filtered(using:)`](filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving set and returns a new set containing the objects for which the predicate returns true.
- [`member(_:)`](member(__)~8c1c2e.md) — Determines whether a given object is present in the set, and returns that object if it is.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the set.
- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given block using each object in the set.
- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given block using each object in the set, using the specified enumeration options.
- [`objects(passingTest:)`](objects(passingtest_)~130ef0.md) — Returns a set of objects that pass a test in a given block.
