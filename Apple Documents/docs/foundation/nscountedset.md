---
title: "NSCountedSet"
path: /documentation/foundation/nscountedset
url: https://developer.apple.com/documentation/foundation/nscountedset
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCountedSet

*Class*

A mutable, unordered collection of distinct objects that may appear more than once in the collection.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSCountedSet
```

## Overview

Each distinct object inserted into an [`NSCountedSet`](nscountedset.md) object has a counter associated with it. [`NSCountedSet`](nscountedset.md) keeps track of the number of times objects are inserted and requires that objects be removed the same number of times. Thus, there is only one instance of an object in an [`NSSet`](nsset.md) object even if the object has been added to the set multiple times. The [`count`](nsset/count.md) method defined by the superclass [`NSSet`](nsset.md) has special significance; it returns the number of distinct objects, not the total number of times objects are represented in the set. The [`NSSet`](nsset.md) and [`NSMutableSet`](nsmutableset.md) classes are provided for static and dynamic sets, respectively, whose elements are distinct.

While [`NSCountedSet`](nscountedset.md) and [`CFBag`](../corefoundation/cfbag.md) are not toll-free bridged, they provide similar functionality. For more information about `CFBag`, see the [`CFBag`](../corefoundation/cfbag.md).

### Subclassing Notes

Because [`NSCountedSet`](nscountedset.md) is not a class cluster, it does not have primitive methods that provide the basis for its implementation. In general, there should be little need for subclassing.

#### Methods to Override

If you subclass [`NSCountedSet`](nscountedset.md), you must override any method of which you want to change the behavior.

If you change the primitive behavior of an [`NSCountedSet`](nscountedset.md), for instance if you change how objects are stored, you must override all of the affected methods. These include:

- [`add(_:)`](nscountedset/add(__)~29d7c7.md)
- [`remove(_:)`](nscountedset/remove(__)~429b14.md)
- [`objectEnumerator()`](nscountedset/objectenumerator().md)
- [`count(for:)`](nscountedset/count(for_)~c0e873.md)

If you change the primitive behavior, you must also override the primitive methods of [`NSSet`](nsset.md) and [`NSMutableSet`](nsmutableset.md).

## Topics

### Initializing a Counted Set

- [`init(array:)`](nscountedset/init(array_)~c3ba9b.md) — Returns a counted set object initialized with the contents of a given array.
- [`init(set:)`](nscountedset/init(set_)~4a6c6e.md) — Returns a counted set object initialized with the contents of a given set.
- [`init(capacity:)`](nscountedset/init(capacity_)~5a10cc.md) — Returns a counted set object initialized with enough memory to hold a given number of objects.

### Adding and Removing Entries

- [`add(_:)`](nscountedset/add(__)~29d7c7.md) — Adds a given object to the set.
- [`remove(_:)`](nscountedset/remove(__)~429b14.md) — Removes a given object from the set.

### Examining a Counted Set

- [`count(for:)`](nscountedset/count(for_)~c0e873.md) — Returns the count associated with a given object in the set.
- [`objectEnumerator()`](nscountedset/objectenumerator().md) — Returns an enumerator object that lets you access each object in the set once, independent of its count.

## Relationships

### Inherits From

- [`NSMutableSet`](nsmutableset.md) — A dynamic unordered collection of unique objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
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

- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.
- [`NSMutableOrderedSet`](nsmutableorderedset.md) — A dynamic, ordered collection of unique objects.
