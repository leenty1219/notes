---
title: "NSMutableSet"
path: /documentation/foundation/nsmutableset
url: https://developer.apple.com/documentation/foundation/nsmutableset
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableSet

*Class*

A dynamic unordered collection of unique objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableSet
```

## Overview

You can use this type in Swift instead of a [`Set`](../swift/set.md) in cases that require reference semantics.

The `NSMutableSet` class declares the programmatic interface to a mutable, unordered collection of distinct objects.

The [`NSCountedSet`](nscountedset.md) class, which is a concrete subclass of `NSMutableSet`, supports mutable sets that can contain multiple instances of the same element. The [`NSSet`](nsset.md) class supports creating and managing immutable sets.

NSMutableSet is “toll-free bridged” with its Core Foundation counterpart, [`CFMutableSet`](../corefoundation/cfmutableset.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

### Subclassing Notes

There should be little need of subclassing. If you need to customize behavior, it is often better to consider composition instead of subclassing.

#### Methods to Override

In a subclass, you must override both of its primitive methods:

- [`add(_:)`](nsmutableset/add(__)~29d7c7.md)
- [`remove(_:)`](nsmutableset/remove(__)~429b14.md)

You must also override the primitive methods of the [`NSSet`](nsset.md) class.

## Topics

### Creating a mutable set

- [`init(capacity:)`](nsmutableset/init(capacity_)~5a10cc.md) — Returns an initialized mutable set with a given initial capacity.
- [`init()`](nsmutableset/init().md) — Initializes a newly allocated set.

### Adding and removing entries

- [`add(_:)`](nsmutableset/add(__)~29d7c7.md) — Adds a given object to the set, if it is not already a member.
- [`filter(using:)`](nsmutableset/filter(using_)~262a8f.md) — Evaluates a given predicate against the set’s content and removes from the set those objects for which the predicate returns false.
- [`remove(_:)`](nsmutableset/remove(__)~429b14.md) — Removes a given object from the set.
- [`removeAllObjects()`](nsmutableset/removeallobjects().md) — Empties the set of all of its members.
- [`addObjects(from:)`](nsmutableset/addobjects(from_)~01b8a0.md) — Adds to the set each object contained in a given array that is not already a member.

### Combining and recombining sets

- [`union(_:)`](nsmutableset/union(__)~601923.md) — Adds each object in another given set to the receiving set, if not present.
- [`minus(_:)`](nsmutableset/minus(__)~95cd3d.md) — Removes each object in another given set from the receiving set, if present.
- [`intersect(_:)`](nsmutableset/intersect(__)~bd9aeb.md) — Removes from the receiving set each object that isn’t a member of another given set.
- [`setSet(_:)`](nsmutableset/setset(__)~5412b6.md) — Empties the receiving set, then adds each object contained in another given set.

### Initializers

- [`init(coder:)`](nsmutableset/init(coder_)~4dd5ba.md)
- [`init(objects:count:)`](nsmutableset/init(objects_count_)~2ede50.md)

## Relationships

### Inherits From

- [`NSSet`](nsset.md) — A static, unordered collection of unique objects.

### Inherited By

- [`NSCountedSet`](nscountedset.md) — A mutable, unordered collection of distinct objects that may appear more than once in the collection.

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
