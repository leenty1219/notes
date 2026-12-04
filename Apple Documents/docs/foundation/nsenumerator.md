---
title: "NSEnumerator"
path: /documentation/foundation/nsenumerator
url: https://developer.apple.com/documentation/foundation/nsenumerator
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSEnumerator

*Class*

An abstract class whose subclasses enumerate collections of objects, such as arrays and dictionaries.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSEnumerator
```

## Overview

All creation methods are defined in the collection classes—such as [`NSArray`](nsarray.md), [`NSSet`](nsset.md), and [`NSDictionary`](nsdictionary.md)—which provide special [`NSEnumerator`](nsenumerator.md) objects with which to enumerate their contents. For example, `NSArray` has two methods that return an [`NSEnumerator`](nsenumerator.md) object: [`objectEnumerator()`](nsset/objectenumerator().md) and [`reverseObjectEnumerator()`](nsarray/reverseobjectenumerator().md). `NSDictionary` also has two methods that return an [`NSEnumerator`](nsenumerator.md) object: [`keyEnumerator()`](nsdictionary/keyenumerator().md) and [`objectEnumerator()`](nsdictionary/objectenumerator().md). These methods let you enumerate the contents of a dictionary by key or by value, respectively.

You send [`nextObject()`](nsenumerator/nextobject().md) repeatedly to a newly created [`NSEnumerator`](nsenumerator.md) object to have it return the next object in the original collection. When the collection is exhausted, `nil` is returned. You cannot “reset” an enumerator after it has exhausted its collection. To enumerate a collection again, you need a new enumerator.

The enumerator subclasses used by `NSArray`, `NSDictionary`, and `NSSet` retain the collection during enumeration. When the enumeration is exhausted, the collection is released.

> **Note**
>
>  In Objective-C, it is not safe to modify a mutable collection while enumerating through it. Some enumerators may currently allow enumeration of a collection that is modified, but this behavior is not guaranteed to be supported in the future.

## Topics

### Getting the Enumerated Objects

- [`allObjects`](nsenumerator/allobjects.md) — The array of unenumerated objects.
- [`nextObject()`](nsenumerator/nextobject().md) — Returns the next object from the collection being enumerated.

### Default Implementations

- [Sequence Implementations](nsenumerator/sequence-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`FileManager.DirectoryEnumerator`](filemanager/directoryenumerator.md) — An object that enumerates the contents of a directory.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Iteration

- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSFastEnumerationIterator`](nsfastenumerationiterator.md)
- [`NSIndexSetIterator`](nsindexsetiterator.md) — An iterator suitable for enumerating the elements of an index set.
- [`NSEnumerationOptions`](nsenumerationoptions.md) — Options for block enumeration operations.
- [`NSSortOptions`](nssortoptions.md) — Options for block sorting operations.
