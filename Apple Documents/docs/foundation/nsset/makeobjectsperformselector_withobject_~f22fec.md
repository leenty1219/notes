---
title: "makeObjectsPerformSelector:withObject:"
path: /documentation/foundation/nsset/makeobjectsperformselector:withobject:
url: https://developer.apple.com/documentation/foundation/nsset/makeobjectsperformselector:withobject:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# makeObjectsPerformSelector:withObject:

*Instance Method*

Sends a message specified by a given selector to each object in the set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) makeObjectsPerformSelector:(SEL) aSelector withObject:(id) argument;
```

## Parameters

- `aSelector`: A selector that specifies the message to send to the set’s members. The method must take a single argument of type `id`. The method should not, as a side effect, modify the set. The value must not be `NULL`.
- `argument`: The object to pass as an argument to the method specified by `aSelector`.

## Discussion

The message specified by `aSelector` is sent, with `argument` as the argument, once to each member of the set. This method raises an `NSInvalidArgumentException` if `aSelector` is `NULL`.

## See Also

### Accessing Set Members

- [`allObjects`](allobjects.md) — An array containing the set’s members, or an empty array if the set has no members.
- [`anyObject()`](anyobject().md) — Returns one of the objects in the set, or `nil` if the set contains no objects.
- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the set.
- [`filtered(using:)`](filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving set and returns a new set containing the objects for which the predicate returns true.
- [`makeObjectsPerformSelector:`](makeobjectsperformselector_~c36c42.md) — Sends a message specified by a given selector to each object in the set.
- [`member(_:)`](member(__)~8c1c2e.md) — Determines whether a given object is present in the set, and returns that object if it is.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the set.
- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given block using each object in the set.
- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given block using each object in the set, using the specified enumeration options.
- [`objects(passingTest:)`](objects(passingtest_)~130ef0.md) — Returns a set of objects that pass a test in a given block.
- [`objects(options:passingTest:)`](objects(options_passingtest_)~efc707.md) — Returns a set of objects that pass a test in a given block, using the specified enumeration options.
