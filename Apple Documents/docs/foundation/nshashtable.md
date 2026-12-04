---
title: "NSHashTable"
path: /documentation/foundation/nshashtable
url: https://developer.apple.com/documentation/foundation/nshashtable
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHashTable

*Class*

A collection similar to a set, but with broader range of available memory semantics.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSHashTable<ObjectType> where ObjectType : AnyObject
```

## Overview

The hash table is modeled after [`NSSet`](nsset.md) with the following differences:

- It can hold weak references to its members.
- Its members may be copied on input or may use pointer identity for equality and hashing.
- It can contain arbitrary pointers (its members are not constrained to being objects).

You can configure an [`NSHashTable`](nshashtable.md) instance to operate on arbitrary pointers and not just objects, although typically you are encouraged to use the C function API for void * pointers. The object-based API (such as [`add(_:)`](nshashtable/add(__)~29d7c7.md)) will not work for non-object pointers without type-casting.

Because of its options, `NSHashTable` is not a set because it can behave differently (for example, if pointer equality is specified two `isEqual:` strings will both be entered).

When configuring hash tables, note that only the options listed in [`NSHashTableOptions`](nshashtableoptions.md) guarantee that the rest of the API will work correctly—including copying, archiving, and fast enumeration. While other [`NSPointerFunctions`](nspointerfunctions.md) options are used for certain configurations, such as to hold arbitrary pointers, not all combinations of the options are valid. With some combinations the hash table may not work correctly, or may not even be initialized correctly.

### Subclassing Notes

`NSHashTable` is not suitable for subclassing.

## Topics

### Initialization

- [`init(options:capacity:)`](nshashtable/init(options_capacity_)~a5eb55.md) — Returns a hash table initialized with the given attributes.
- [`init(pointerFunctions:capacity:)`](nshashtable/init(pointerfunctions_capacity_)~79bc03.md) — Returns a hash table initialized with the given functions and capacity.

### Convenience Constructors

- [`weakObjects()`](nshashtable/weakobjects().md) — Returns a new hash table for storing weak references to its contents.
- [`init(options:)`](nshashtable/init(options_)~c06e43.md) — Returns a hash table with given pointer functions options.

### Accessing Content

- [`anyObject`](nshashtable/anyobject.md) — One of the objects in the hash table.
- [`allObjects`](nshashtable/allobjects.md) — The hash table’s members.
- [`setRepresentation`](nshashtable/setrepresentation.md) — A set that contains the hash table’s members.
- [`count`](nshashtable/count.md) — The number of elements in the hash table.
- [`contains(_:)`](nshashtable/contains(__)~6f3567.md) — Returns a Boolean value that indicates whether the hash table contains a given object.
- [`member(_:)`](nshashtable/member(__)~8c1c2e.md) — Determines whether the hash table contains a given object, and returns that object if it is present
- [`objectEnumerator()`](nshashtable/objectenumerator().md) — Returns an enumerator object that lets you access each object in the hash table.

### Manipulating Membership

- [`add(_:)`](nshashtable/add(__)~29d7c7.md) — Adds a given object to the hash table.
- [`remove(_:)`](nshashtable/remove(__)~429b14.md) — Removes a given object from the hash table.
- [`removeAllObjects()`](nshashtable/removeallobjects().md) — Removes all objects from the hash table.

### Comparing Hash Tables

- [`intersect(_:)`](nshashtable/intersect(__)~bd9aeb.md) — Removes from the receiving hash table each element that isn’t a member of another given hash table.
- [`intersects(_:)`](nshashtable/intersects(__)~05159f.md) — Returns a Boolean value that indicates whether a given hash table intersects with the receiving hash table.
- [`isSubset(of:)`](nshashtable/issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether every element in the receiving hash table is also present in another given hash table.
- [`isEqual(to:)`](nshashtable/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given hash table is equal to the receiving hash table.

### Set Functions

- [`minus(_:)`](nshashtable/minus(__)~95cd3d.md) — Removes each element in another given hash table from the receiving hash table, if present.
- [`union(_:)`](nshashtable/union(__)~601923.md) — Adds each element in another given hash table to the receiving hash table, if not present.

### Accessing Pointer Functions

- [`pointerFunctions`](nshashtable/pointerfunctions.md) — The pointer functions for the hash table.
- [`NSPointerFunctions`](nspointerfunctions.md) — An instance of `NSPointerFunctions` defines callout functions appropriate for managing a pointer reference held somewhere else.

### Constants

- [`NSHashTableOptions`](nshashtableoptions.md) — Components in a bit-field to specify the behavior of elements in an [`NSHashTable`](nshashtable.md) object.

### Deprecated

- [Legacy Hash Table Implementation](legacy-hash-table-implementation.md)

### Initializers

- [`init(coder:)`](nshashtable/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Pointer Collections

- [`NSPointerArray`](nspointerarray.md) — A collection similar to an array, but with a broader range of available memory semantics.
- [`NSMapTable`](nsmaptable.md) — A collection similar to a dictionary, but with a broader range of available memory semantics.
