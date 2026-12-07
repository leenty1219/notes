---
title: "NSOrderedSet"
path: /documentation/foundation/nsorderedset
url: https://developer.apple.com/documentation/foundation/nsorderedset
kind: class
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSOrderedSet

*Class*

A static, ordered collection of unique objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSOrderedSet
```

## Overview

[`NSOrderedSet`](nsorderedset.md) declares the programmatic interface for static sets of distinct objects. You establish a static set’s entries when it’s created, and thereafter the entries can’t be modified. [`NSMutableOrderedSet`](nsmutableorderedset.md), on the other hand, declares a programmatic interface for dynamic sets of distinct objects. A dynamic—or mutable—set allows the addition and deletion of entries at any time, automatically allocating memory as needed.

You can use ordered sets as an alternative to arrays when the order of elements is important and performance in testing whether an object is contained in the set is a consideration—testing for membership of an array is slower than testing for membership of a set.

## Topics

### Creating an Ordered Set

- [`init(objects:count:)`](nsorderedset/init(objects_count_)-3ny0m~7744e0.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.

### Initializing an Ordered Set

- [`init(array:)`](nsorderedset/init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(array:copyItems:)`](nsorderedset/init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated set with the objects that are contained in a given array, optionally copying the items.
- [`init(array:range:copyItems:)`](nsorderedset/init(array_range_copyitems_)~a152db.md) — Initializes a newly allocated set with the objects that are contained in the specified range of an array, optionally copying the items.
- [`init(object:)`](nsorderedset/init(object_)~3d51e2.md) — Initializes a new ordered set with the object.
- [`init(objects:count:)`](nsorderedset/init(objects_count_)-2ai32~6fe50a.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(orderedSet:)`](nsorderedset/init(orderedset_)~3dc903.md) — Initializes a new ordered set with the contents of a set.
- [`init(orderedSet:copyItems:)`](nsorderedset/init(orderedset_copyitems_)~d4fe74.md) — Initializes a new ordered set with the contents of a set, optionally copying the items.
- [`init(orderedSet:range:copyItems:)`](nsorderedset/init(orderedset_range_copyitems_)~6d937d.md) — Initializes a new ordered set with the contents of an ordered set, optionally copying the items.
- [`init(set:)`](nsorderedset/init(set_)~4a6c6e.md) — Initializes a new ordered set with the contents of a set.
- [`init(set:copyItems:)`](nsorderedset/init(set_copyitems_)~8176c9.md) — Initializes a new ordered set with the contents of a set, optionally copying the objects in the set.
- [`init()`](nsorderedset/init().md) — Initializes a newly allocated ordered set.

### Counting Entries

- [`count`](nsorderedset/count.md) — The number of members in the set.

### Accessing Set Members

- [`contains(_:)`](nsorderedset/contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the ordered set.
- [`enumerateObjects(at:options:using:)`](nsorderedset/enumerateobjects(at_options_using_)~becdab.md) — Executes a given block using the objects in the ordered set at the specified indexes.
- [`enumerateObjects(_:)`](nsorderedset/enumerateobjects(__)~b60924.md) — Executes a given block using each object in the ordered set.
- [`enumerateObjects(options:using:)`](nsorderedset/enumerateobjects(options_using_)~fef243.md) — Executes a given block using each object in the set, using the specified enumeration options.
- [`firstObject`](nsorderedset/firstobject.md) — The first object in the ordered set.
- [`lastObject`](nsorderedset/lastobject.md) — The last object in the ordered set.
- [`object(at:)`](nsorderedset/object(at_)~332492.md) — Returns the object at the specified index of the set.
- [`subscript(_:)`](nsorderedset/subscript(__)~a99b68.md) — Returns the object at the specified index of the set.
- [`objects(at:)`](nsorderedset/objects(at_)~6cc4ef.md) — Returns the objects in the ordered set at the specified indexes.
- [`index(of:)`](nsorderedset/index(of_)~d777b6.md) — Returns the index of the specified object.
- [`index(of:inSortedRange:options:usingComparator:)`](nsorderedset/index(of_insortedrange_options_usingcomparator_)~a65990.md) — Returns the index, within a specified range, of an object compared with elements in the ordered set using a given NSComparator block.
- [`index(ofObjectAt:options:passingTest:)`](nsorderedset/index(ofobjectat_options_passingtest_)~4abe6a.md) — Returns the index, from a given set of indexes, of the object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`index(ofObjectPassingTest:)`](nsorderedset/index(ofobjectpassingtest_)~5b8d75.md) — Returns the index of the object in the ordered set that passes a test in a given block.
- [`index(_:ofObjectPassingTest:)`](nsorderedset/index(__ofobjectpassingtest_)~b81adc.md) — Returns the index of an object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`indexes(ofObjectsAt:options:passingTest:)`](nsorderedset/indexes(ofobjectsat_options_passingtest_)~46089f.md) — Returns the index, from a given set of indexes, of the object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`indexes(ofObjectsPassingTest:)`](nsorderedset/indexes(ofobjectspassingtest_)~0a8bd5.md) — Returns the index of the object in the ordered set that passes a test in a given block.
- [`indexes(options:ofObjectsPassingTest:)`](nsorderedset/indexes(options_ofobjectspassingtest_)~14085c.md) — Returns the index of an object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`objectEnumerator()`](nsorderedset/objectenumerator().md) — Returns an enumerator object that lets you access each object in the ordered set.
- [`reverseObjectEnumerator()`](nsorderedset/reverseobjectenumerator().md) — Returns an enumerator object that lets you access each object in the ordered set.
- [`reversed`](nsorderedset/reversed.md) — An ordered set in the reverse order.

### Key-Value Coding Support

- [`setValue(_:forKey:)`](nsorderedset/setvalue(__forkey_)~d0d7c8.md) — Invokes `setValue:forKey:` on each of the receiver’s members using the specified value and key
- [`value(forKey:)`](nsorderedset/value(forkey_)~1e7783.md) — Returns an ordered set containing the results of invoking `valueForKey:` using key on each of the ordered set’s objects.

### Key-Value Observing Support

- [`addObserver(_:forKeyPath:options:context:)`](nsorderedset/addobserver(__forkeypath_options_context_)~f8b213.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](nsorderedset/removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:context:)`](nsorderedset/removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.

### Comparing Sets

- [`isEqual(to:)`](nsorderedset/isequal(to_)~36f94a.md) — Compares the receiving ordered set to another ordered set.
- [`intersects(_:)`](nsorderedset/intersects(__)~05159f.md) — Returns a Boolean value that indicates whether at least one object in the receiving ordered set is also present in another given ordered set.
- [`intersectsSet(_:)`](nsorderedset/intersectsset(__)~e229a7.md) — Returns a Boolean value that indicates whether at least one object in the receiving ordered set is also present in another given set.
- [`isSubset(of:)`](nsorderedset/issubset(of_)-7brc~5709f8.md) — Returns a Boolean value that indicates whether every object in the receiving ordered set is also present in another given ordered set.
- [`isSubset(of:)`](nsorderedset/issubset(of_)-8zx9x~2b696a.md) — Returns a Boolean value that indicates whether every object in the receiving ordered set is also present in another given set.

### Creating a Sorted Array

- [`sortedArray(using:)`](nsorderedset/sortedarray(using_)~57e5f7.md) — Returns an array of the ordered set’s elements sorted as specified by a given array of sort descriptors.
- [`sortedArray(comparator:)`](nsorderedset/sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving ordered set’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block
- [`sortedArray(options:usingComparator:)`](nsorderedset/sortedarray(options_usingcomparator_)~2ec856.md) — Returns an array that lists the receiving ordered set’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.

### Filtering Ordered Sets

- [`filtered(using:)`](nsorderedset/filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving ordered set and returns a new ordered set containing the objects for which the predicate returns true.

### Describing a Set

- [`description`](nsorderedset/description.md) — A string that represents the contents of the ordered set, formatted as a property list.
- [`description(withLocale:)`](nsorderedset/description(withlocale_)~61f96a.md) — Returns a string that represents the contents of the ordered set, formatted as a property list.
- [`description(withLocale:indent:)`](nsorderedset/description(withlocale_indent_)~f1fc92.md) — Returns a string that represents the contents of the ordered set, formatted as a property list.

### Converting Other Collections

- [`array`](nsorderedset/array.md) — A representation of the ordered set as an array.
- [`set`](nsorderedset/set.md) — A representation of the set containing the contents of the ordered set.

### Comparing with Another Set

- [`NSOrderedCollectionDifference`](nsorderedcollectiondifference.md) — An object representing the difference between two ordered collections.
- [`NSOrderedCollectionDifferenceCalculationOptions`](nsorderedcollectiondifferencecalculationoptions.md) — Constants that specify the options to use when creating an ordered collection difference.

### Initializers

- [`init(coder:)`](nsorderedset/init(coder_)~4dd5ba.md)
- [`init(objects:)`](nsorderedset/init(objects_)~a3195a.md)

### Default Implementations

- [ExpressibleByArrayLiteral Implementations](nsorderedset/expressiblebyarrayliteral-implementations.md)
- [Sequence Implementations](nsorderedset/sequence-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableOrderedSet`](nsmutableorderedset.md) — A dynamic, ordered collection of unique objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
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

## See Also

### Specialized Sets

- [`NSCountedSet`](nscountedset.md) — A mutable, unordered collection of distinct objects that may appear more than once in the collection.
- [`NSMutableOrderedSet`](nsmutableorderedset.md) — A dynamic, ordered collection of unique objects.
