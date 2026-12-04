---
title: "NSMutableArray"
path: /documentation/foundation/nsmutablearray
url: https://developer.apple.com/documentation/foundation/nsmutablearray
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableArray

*Class*

A dynamic ordered collection of objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableArray
```

## Overview

You can use this type in Swift instead of an [`Array`](../swift/array.md) variable in cases that require reference semantics.

The `NSMutableArray` class declares the programmatic interface to objects that manage a modifiable array of objects. This class adds insertion and deletion operations to the basic array-handling behavior inherited from [`NSArray`](nsarray.md).

NSMutableArray is “toll-free bridged” with its Core Foundation counterpart, [`CFMutableArray`](../corefoundation/cfmutablearray.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

### Accessing Values Using Subscripting

In addition to the provided instance methods, such as [`replaceObject(at:with:)`](nsmutablearray/replaceobject(at_with_)~5c4b29.md), you can access `NSArray` values by their indexes using *subscripting*.

**Swift**

```swift
mutableArray[3] = "someValue"
```

**Objective-C**

```objc
mutableArray[3] = @"someValue";
```

### Subclassing Notes

There is typically little reason to subclass `NSMutableArray`. The class does well what it is designed to do—maintain a mutable, ordered collection of objects. But there are situations where a custom `NSArray` object might come in handy. Here are a few possibilities:

- Changing how `NSMutableArray` stores the elements of its collection. You might do this for performance reasons or for better compatibility with legacy code.
- Acquiring more information about what is happening to the collection (for example, statistics gathering).

#### Methods to Override

`NSMutableArray` defines five primitive methods:

- [`insert(_:at:)`](nsmutablearray/insert(__at_)-5dbx5~7174ca.md)
- [`removeObject(at:)`](nsmutablearray/removeobject(at_)~9ac5d6.md)
- [`add(_:)`](nsmutablearray/add(__)~29d7c7.md)
- [`removeLastObject()`](nsmutablearray/removelastobject().md)
- [`replaceObject(at:with:)`](nsmutablearray/replaceobject(at_with_)~5c4b29.md)

In a subclass, you must override all these methods. You must also override the primitive methods of the [`NSArray`](nsarray.md) class.

## Topics

### Creating and Initializing a Mutable Array

- [`init(contentsOfURL:)`](nsmutablearray/init(contentsofurl_)~9663fe.md) — Creates and returns a mutable array containing the contents specified by a given URL.
- [`init()`](nsmutablearray/init().md) — Initializes a newly allocated array.
- [`init(capacity:)`](nsmutablearray/init(capacity_)~5a10cc.md) — Returns an array, initialized with enough memory to initially hold a given number of objects.

### Adding Objects

- [`add(_:)`](nsmutablearray/add(__)~29d7c7.md) — Inserts a given object at the end of the array.
- [`addObjects(from:)`](nsmutablearray/addobjects(from_)~01b8a0.md) — Adds the objects contained in another given array to the end of the receiving array’s content.
- [`insert(_:at:)`](nsmutablearray/insert(__at_)-5dbx5~7174ca.md) — Inserts a given object into the array’s contents at a given index.
- [`insert(_:at:)`](nsmutablearray/insert(__at_)-73pln~f5f9c2.md) — Inserts the objects in the provided array into the receiving array at the specified indexes.

### Removing Objects

- [`removeAllObjects()`](nsmutablearray/removeallobjects().md) — Empties the array of all its elements.
- [`removeLastObject()`](nsmutablearray/removelastobject().md) — Removes the object with the highest-valued index in the array
- [`remove(_:)`](nsmutablearray/remove(__)~429b14.md) — Removes all occurrences in the array of a given object.
- [`remove(_:in:)`](nsmutablearray/remove(__in_)~4d261b.md) — Removes all occurrences within a specified range in the array of a given object.
- [`removeObject(at:)`](nsmutablearray/removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`removeObjects(at:)`](nsmutablearray/removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the array.
- [`removeObject(identicalTo:)`](nsmutablearray/removeobject(identicalto_)~f3e74c.md) — Removes all occurrences of a given object in the array.
- [`removeObject(identicalTo:in:)`](nsmutablearray/removeobject(identicalto_in_)~3e92bd.md) — Removes all occurrences of `anObject` within the specified range in the array.
- [`removeObjects(fromIndices:numIndices:)`](nsmutablearray/removeobjects(fromindices_numindices_)~48a02c.md) — Removes the specified number of objects from the array, beginning at the specified index. *(deprecated)*
- [`removeObjects(in:)`](nsmutablearray/removeobjects(in_)-4yb26~9947f7.md) — Removes from the receiving array the objects in another given array.
- [`removeObjects(in:)`](nsmutablearray/removeobjects(in_)-1udmn~bcb40f.md) — Removes from the array each of the objects within a given range.

### Replacing Objects

- [`replaceObject(at:with:)`](nsmutablearray/replaceobject(at_with_)~5c4b29.md) — Replaces the object at `index` with `anObject`.
- [`replaceObjects(at:with:)`](nsmutablearray/replaceobjects(at_with_)~4de3a3.md) — Replaces the objects in the receiving array at locations specified with the objects from a given array.
- [`replaceObjects(in:withObjectsFrom:range:)`](nsmutablearray/replaceobjects(in_withobjectsfrom_range_)~d28e39.md) — Replaces the objects in the receiving array specified by one given range with the objects in another array specified by another range.
- [`replaceObjects(in:withObjectsFrom:)`](nsmutablearray/replaceobjects(in_withobjectsfrom_)~46e2ea.md) — Replaces the objects in the receiving array specified by a given range with all of the objects from a given array.
- [`setArray(_:)`](nsmutablearray/setarray(__)~8fc8b5.md) — Sets the receiving array’s elements to those in another given array.

### Filtering Content

- [`filter(using:)`](nsmutablearray/filter(using_)~262a8f.md) — Evaluates a given predicate against the array’s content and leaves only objects that match.

### Rearranging Content

- [`exchangeObject(at:withObjectAt:)`](nsmutablearray/exchangeobject(at_withobjectat_)~725c0d.md) — Exchanges the objects in the array at given indexes.
- [`sort(using:)`](nsmutablearray/sort(using_)-4eh07~e5eb09.md) — Sorts the receiver using a given array of sort descriptors.
- [`sort(comparator:)`](nsmutablearray/sort(comparator_)~7a5f69.md) — Sorts the receiver in ascending order using the comparison method specified by a given [`Comparator`](comparator.md) block.
- [`sort(options:usingComparator:)`](nsmutablearray/sort(options_usingcomparator_)~704d33.md) — Sorts the receiver in ascending order using the specified options and the comparison method specified by a given [`Comparator`](comparator.md) block.
- [`sort(_:context:)`](nsmutablearray/sort(__context_)~006471.md) — Sorts the receiver in ascending order as defined by the comparison function `compare`.
- [`sort(using:)`](nsmutablearray/sort(using_)-537vs~522b26.md) — Sorts the receiver in ascending order, as determined by the comparison method specified by a given selector.

### Initializers

- [`init(coder:)`](nsmutablearray/init(coder_)~4dd5ba.md)
- [`init(objects:count:)`](nsmutablearray/init(objects_count_)~2ede50.md)

### Default Implementations

- [NSMutableArray Implementations](nsmutablearray/nsmutablearray-implementations.md)

## Relationships

### Inherits From

- [`NSArray`](nsarray.md) — A static ordered collection of objects.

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
