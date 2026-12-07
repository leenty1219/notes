---
title: "NSMutableOrderedSet"
path: /documentation/foundation/nsmutableorderedset
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset
kind: class
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableOrderedSet

*Class*

A dynamic, ordered collection of unique objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableOrderedSet
```

## Overview

[`NSMutableOrderedSet`](nsmutableorderedset.md) objects are not like C arrays. That is, even though you may specify a size when you create a mutable ordered set, the specified size is regarded as a “hint”; the actual size of the set is still 0. This means that you cannot insert an object at an index greater than the current count of an set. For example, if a set contains two objects, its size is 2, so you can add objects at indices 0, 1, or 2. Index 3 is illegal and out of bounds; if you try to add an object at index 3 (when the size of the array is 2), `NSMutableOrderedSet` raises an exception.

## Topics

### Creating a Mutable Ordered Set

- [`init(capacity:)`](nsmutableorderedset/init(capacity_)~5a10cc.md) — Returns an initialized mutable ordered set with a given initial capacity.
- [`init()`](nsmutableorderedset/init().md) — Initializes a newly allocated mutable ordered set.

### Adding, Removing, and Reordering Entries

- [`add(_:)`](nsmutableorderedset/add(__)~29d7c7.md) — Appends a given object to the end of the mutable ordered set, if it is not already a member.
- [`add(_:count:)`](nsmutableorderedset/add(__count_)~22f47b.md) — Appends the given number of objects from a given C array to the end of the mutable ordered set.
- [`addObjects(from:)`](nsmutableorderedset/addobjects(from_)~01b8a0.md) — Appends to the end of the mutable ordered set each object contained in a given array that is not already a member.
- [`insert(_:at:)`](nsmutableorderedset/insert(__at_)-7qg51~3b1ece.md) — Inserts the given object at the specified index of the mutable ordered set, if it is not already a member.
- [`insert(_:at:)`](nsmutableorderedset/insert(__at_)-3ncnm~15e75c.md) — Inserts the objects in the array at the specified indexes.
- [`remove(_:)`](nsmutableorderedset/remove(__)~429b14.md) — Removes a given object from the mutable ordered set.
- [`removeObject(at:)`](nsmutableorderedset/removeobject(at_)~9ac5d6.md) — Removes a the object at the specified index from the mutable ordered set.
- [`removeObjects(at:)`](nsmutableorderedset/removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the mutable ordered set.
- [`removeObjects(in:)`](nsmutableorderedset/removeobjects(in_)-8h2kh~8cdaa5.md) — Removes the objects in the array from the mutable ordered set.
- [`removeObjects(in:)`](nsmutableorderedset/removeobjects(in_)-9jkis~76967b.md) — Removes from the mutable ordered set each of the objects within a given range.
- [`removeAllObjects()`](nsmutableorderedset/removeallobjects().md) — Removes all the objects from the mutable ordered set.
- [`replaceObject(at:with:)`](nsmutableorderedset/replaceobject(at_with_)~5c4b29.md) — Replaces the object at the specified index with the new object.
- [`replaceObjects(at:with:)`](nsmutableorderedset/replaceobjects(at_with_)~4de3a3.md) — Replaces the objects at the specified indexes with the new objects.
- [`replaceObjects(in:with:count:)`](nsmutableorderedset/replaceobjects(in_with_count_)~88f014.md) — Replaces the objects in the receiving mutable ordered set at the range with the specified number of objects from a given C array.
- [`setObject(_:at:)`](nsmutableorderedset/setobject(__at_)~0442f4.md) — Appends or replaces the object at the specified index.
- [`moveObjects(at:to:)`](nsmutableorderedset/moveobjects(at_to_)~b9ebe8.md) — Moves the objects at the specified indexes to the new location.
- [`exchangeObject(at:withObjectAt:)`](nsmutableorderedset/exchangeobject(at_withobjectat_)~725c0d.md) — Exchanges the object at the specified index with the object at the other index.
- [`filter(using:)`](nsmutableorderedset/filter(using_)~262a8f.md) — Evaluates a given predicate against the mutable ordered set’s content and leaves only objects that match.

### Sorting Entries

- [`sort(using:)`](nsmutableorderedset/sort(using_)~19da7e.md) — Sorts the receiving ordered set using a given array of sort descriptors.
- [`sort(comparator:)`](nsmutableorderedset/sort(comparator_)~7a5f69.md) — Sorts the mutable ordered set using the comparison method specified by the comparator block.
- [`sort(options:usingComparator:)`](nsmutableorderedset/sort(options_usingcomparator_)~704d33.md) — Sorts the mutable ordered set using the specified options and the comparison method specified by a given comparator block.
- [`sortRange(_:options:usingComparator:)`](nsmutableorderedset/sortrange(__options_usingcomparator_)~cea0f3.md) — Sorts the specified range of the mutable ordered set using the specified options and the comparison method specified by a given comparator block.

### Combining and Recombining Entries

- [`intersect(_:)`](nsmutableorderedset/intersect(__)~bd9aeb.md) — Removes from the receiving ordered set each object that isn’t a member of another ordered set.
- [`intersectSet(_:)`](nsmutableorderedset/intersectset(__)~4fdaec.md) — Removes from the receiving ordered set each object that isn’t a member of another set.
- [`minus(_:)`](nsmutableorderedset/minus(__)~95cd3d.md) — Removes each object in another given ordered set from the receiving mutable ordered set, if present.
- [`minusSet(_:)`](nsmutableorderedset/minusset(__)~0f625c.md) — Removes each object in another given set from the receiving mutable ordered set, if present.
- [`union(_:)`](nsmutableorderedset/union(__)~601923.md) — Adds each object in another given ordered set to the receiving mutable ordered set, if not present.
- [`unionSet(_:)`](nsmutableorderedset/unionset(__)~2ecf31.md) — Adds each object in another given set to the receiving mutable ordered set, if not present.

### Initializers

- [`init(coder:)`](nsmutableorderedset/init(coder_)~4dd5ba.md)
- [`init(objects:count:)`](nsmutableorderedset/init(objects_count_)~2ede50.md)

## Relationships

### Inherits From

- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Specialized Sets

- [`NSCountedSet`](nscountedset.md) — A mutable, unordered collection of distinct objects that may appear more than once in the collection.
- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.
