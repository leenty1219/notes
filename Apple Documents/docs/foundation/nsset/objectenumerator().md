---
title: "objectEnumerator()"
path: /documentation/foundation/nsset/objectenumerator()
url: https://developer.apple.com/documentation/foundation/nsset/objectenumerator()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objectEnumerator()

*Instance Method*

Returns an enumerator object that lets you access each object in the set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objectEnumerator() -> NSEnumerator
```

## Return Value

An enumerator object that lets you access each object in the set.

## Discussion

The following code fragment illustrates how you can use this method.

```objc
NSEnumerator *enumerator = [mySet objectEnumerator];
id value;
 
while ((value = [enumerator nextObject])) {
    /* code that acts on the set’s values */
}
```

When this method is used with mutable subclasses of `NSSet`, your code shouldn’t modify the set during enumeration. If you intend to modify the set, use the [`allObjects`](allobjects.md) method to create a “snapshot” of the set’s members. Enumerate the snapshot, but make your modifications to the original set.

### Special Considerations

It is more efficient to use the fast enumeration protocol (see [`NSFastEnumeration`](../nsfastenumeration.md)). Fast enumeration is available in macOS 10.5 and later and iOS 2.0 and later.

## See Also

### Related Documentation

- [`nextObject()`](../nsenumerator/nextobject().md) — Returns the next object from the collection being enumerated.

### Accessing Set Members

- [`allObjects`](allobjects.md) — An array containing the set’s members, or an empty array if the set has no members.
- [`anyObject()`](anyobject().md) — Returns one of the objects in the set, or `nil` if the set contains no objects.
- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the set.
- [`filtered(using:)`](filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving set and returns a new set containing the objects for which the predicate returns true.
- [`member(_:)`](member(__)~8c1c2e.md) — Determines whether a given object is present in the set, and returns that object if it is.
- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given block using each object in the set.
- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given block using each object in the set, using the specified enumeration options.
- [`objects(passingTest:)`](objects(passingtest_)~130ef0.md) — Returns a set of objects that pass a test in a given block.
- [`objects(options:passingTest:)`](objects(options_passingtest_)~efc707.md) — Returns a set of objects that pass a test in a given block, using the specified enumeration options.
