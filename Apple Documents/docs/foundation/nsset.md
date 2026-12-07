---
title: "NSSet"
path: /documentation/foundation/nsset
url: https://developer.apple.com/documentation/foundation/nsset
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSet

*Class*

A static, unordered collection of unique objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSSet
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

The [`NSSet`](nsset.md), [`NSMutableSet`](nsmutableset.md), and [`NSCountedSet`](nscountedset.md) classes declare the programmatic interface to an unordered collection of objects.

[`NSSet`](nsset.md) declares the programmatic interface for static sets of distinct objects. You establish a static set’s entries when it’s created, and can’t modify the entries after that. [`NSMutableSet`](nsmutableset.md), on the other hand, declares a programmatic interface for dynamic sets of distinct objects. A dynamic — or mutable — set allows the addition and deletion of entries at any time, automatically allocating memory as needed.

Use sets as an alternative to arrays when the order of elements isn’t important and you need to consider performance in testing whether the set contains an object. With an array, testing for membership is slower than with sets.

[`NSSet`](nsset.md) is “toll-free bridged” with its Core Foundation counterpart, [`CFSet`](../corefoundation/cfset.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

In Swift, use this class instead of a [`Set`](../swift/set.md) constant in cases where you require reference semantics.

### Subclassing Notes

There should be little need of subclassing. If you need to customize behavior, it’s often better to consider composition instead of subclassing.

#### Methods to Override

In a subclass, you must override all of its primitive methods:

- [`count`](nsset/count.md)
- [`member(_:)`](nsset/member(__)~8c1c2e.md)
- [`objectEnumerator()`](nsset/objectenumerator().md)

#### Alternatives to Subclassing

Before making a custom class of [`NSSet`](nsset.md), investigate [`NSHashTable`](nshashtable.md) and the corresponding Core Foundation type, [`CFSet`](../corefoundation/cfset.md). Because [`NSSet`](nsset.md) and [`CFSet`](../corefoundation/cfset.md) are “toll-free bridged,” you can substitute a [`CFSet`](../corefoundation/cfset.md) object for a [`NSSet`](nsset.md) object in your code (with appropriate casting). Although they’re corresponding types, [`CFSet`](../corefoundation/cfset.md) and [`NSSet`](nsset.md) don’t have identical interfaces or implementations, and you can sometimes do things with [`CFSet`](../corefoundation/cfset.md) that you can’t easily do with [`NSSet`](nsset.md).

If the behavior you want to add supplements that of the existing class, you could write a category on [`NSSet`](nsset.md). Keep in mind, however, that this category affects all instances of [`NSSet`](nsset.md) that you use, and this might have unintended consequences. Alternatively, you could use composition to achieve the desired behavior.

## Topics

### Creating a Set

- [`init(object:)`](nsset/init(object_)~3d51e2.md) — Creates and returns a set that contains a single given object.
- [`init(objects:count:)`](nsset/init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`adding(_:)`](nsset/adding(__)~2866f2.md) — Returns a new set formed by adding a given object to the receiving set.
- [`addingObjects(from:)`](nsset/addingobjects(from_)-2i31h~382435.md) — Returns a new set formed by adding the objects in a given set to the receiving set.
- [`addingObjects(from:)`](nsset/addingobjects(from_)-544m9~e12720.md) — Returns a new set formed by adding the objects in a given array to the receiving set.

### Initializing a Set

- [`init(array:)`](nsset/init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(objects:count:)`](nsset/init(objects_count_)-7kift~e09a29.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(set:)`](nsset/init(set_)-1xovx~1ef478.md) — Initializes a newly allocated set and adds to it objects from another given set.
- [`init(set:copyItems:)`](nsset/init(set_copyitems_)~8176c9.md) — Initializes a newly allocated set and adds to it members of another given set.
- [`init()`](nsset/init().md) — Initializes a newly allocated set.

### Counting Entries

- [`count`](nsset/count.md) — The number of members in the set.

### Accessing Set Members

- [`allObjects`](nsset/allobjects.md) — An array containing the set’s members, or an empty array if the set has no members.
- [`anyObject()`](nsset/anyobject().md) — Returns one of the objects in the set, or `nil` if the set contains no objects.
- [`contains(_:)`](nsset/contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the set.
- [`filtered(using:)`](nsset/filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving set and returns a new set containing the objects for which the predicate returns true.
- [`member(_:)`](nsset/member(__)~8c1c2e.md) — Determines whether a given object is present in the set, and returns that object if it is.
- [`objectEnumerator()`](nsset/objectenumerator().md) — Returns an enumerator object that lets you access each object in the set.
- [`enumerateObjects(_:)`](nsset/enumerateobjects(__)~b60924.md) — Executes a given block using each object in the set.
- [`enumerateObjects(options:using:)`](nsset/enumerateobjects(options_using_)~fef243.md) — Executes a given block using each object in the set, using the specified enumeration options.
- [`objects(passingTest:)`](nsset/objects(passingtest_)~130ef0.md) — Returns a set of objects that pass a test in a given block.
- [`objects(options:passingTest:)`](nsset/objects(options_passingtest_)~efc707.md) — Returns a set of objects that pass a test in a given block, using the specified enumeration options.

### Comparing Sets

- [`isSubset(of:)`](nsset/issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether every object in the receiving set is also present in another given set.
- [`intersects(_:)`](nsset/intersects(__)~05159f.md) — Returns a Boolean value that indicates whether at least one object in the receiving set is also present in another given set.
- [`isEqual(to:)`](nsset/isequal(to_)~36f94a.md) — Compares the receiving set to another set.
- [`value(forKey:)`](nsset/value(forkey_)~1e7783.md) — Return a set containing the results of invoking `valueForKey:` on each of the receiving set’s members.
- [`setValue(_:forKey:)`](nsset/setvalue(__forkey_)~d0d7c8.md) — Invokes `setValue:forKey:` on each of the set’s members.

### Creating a Sorted Array

- [`sortedArray(using:)`](nsset/sortedarray(using_)~57e5f7.md) — Returns an array of the set’s content sorted as specified by a given array of sort descriptors.

### Key-Value Observing

- [`addObserver(_:forKeyPath:options:context:)`](nsset/addobserver(__forkeypath_options_context_)~f8b213.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:context:)`](nsset/removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](nsset/removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.

### Describing a Set

- [`description`](nsset/description.md) — A string that represents the contents of the set, formatted as a property list.
- [`description(withLocale:)`](nsset/description(withlocale_)~61f96a.md) — Returns a string that represents the contents of the set, formatted as a property list.

### Initializers

- [`init(coder:)`](nsset/init(coder_)~4dd5ba.md)
- [`init(collectionViewIndexPath:)`](nsset/init(collectionviewindexpath_)~1eb327.md)
- [`init(collectionViewIndexPaths:)`](nsset/init(collectionviewindexpaths_)~5eb548.md)
- [`init(objects:)`](nsset/init(objects_)~a3195a.md)
- [`init(set:)`](nsset/init(set_)-7a7ws~03a4fb.md) — Initializes a newly allocated set and adds to it objects from another given set.

### Instance Methods

- [`enumerateIndexPaths(options:using:)`](nsset/enumerateindexpaths(options_using_)~9fa961.md)

### Default Implementations

- [Sequence Implementations](nsset/sequence-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableSet`](nsmutableset.md) — A dynamic unordered collection of unique objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
