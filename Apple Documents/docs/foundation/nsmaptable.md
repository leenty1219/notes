---
title: "NSMapTable"
path: /documentation/foundation/nsmaptable
url: https://developer.apple.com/documentation/foundation/nsmaptable
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMapTable

*Class*

A collection similar to a dictionary, but with a broader range of available memory semantics.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMapTable<KeyType, ObjectType> where KeyType : AnyObject, ObjectType : AnyObject
```

## Mentioned in

- [NSMapTable](legacy-nsmaptable.md)

## Overview

The map table is modeled after [`NSDictionary`](nsdictionary.md) with the following differences:

- Keys and/or values are optionally held “weakly” such that entries are removed when one of the objects is reclaimed.
- Its keys or values may be copied on input or may use pointer identity for equality and hashing.
- It can contain arbitrary pointers (its contents are not constrained to being objects).

You can configure an [`NSMapTable`](nsmaptable.md) instance to operate on arbitrary pointers and not just objects, although typically you are encouraged to use the C function API for void * pointers. The object-based API (such as [`setObject(_:forKey:)`](nsmaptable/setobject(__forkey_)~4e79f7.md)) will not work for non-object pointers without type-casting.

When configuring map tables, note that only the options listed in [`NSMapTableOptions`](nsmaptableoptions.md) guarantee that the rest of the API will work correctly—including copying, archiving, and fast enumeration. While other [`NSPointerFunctions`](nspointerfunctions.md) options are used for certain configurations, such as to hold arbitrary pointers, not all combinations of the options are valid. With some combinations the map table may not work correctly, or may not even be initialized correctly.

### Subclassing Notes

`NSMapTable` is not suitable for subclassing.

## Topics

### Creating and Initializing a Map Table

- [`init(keyOptions:valueOptions:capacity:)`](nsmaptable/init(keyoptions_valueoptions_capacity_)~e9d3fb.md) — Returns a map table, initialized with the given options.
- [`init(keyOptions:valueOptions:)`](nsmaptable/init(keyoptions_valueoptions_)~5415aa.md) — Returns a new map table, initialized with the given options
- [`init(keyPointerFunctions:valuePointerFunctions:capacity:)`](nsmaptable/init(keypointerfunctions_valuepointerfunctions_capacity_)~812d87.md) — Returns a map table, initialized with the given functions.
- [`strongToStrongObjects()`](nsmaptable/strongtostrongobjects().md) — Returns a new map table object which has strong references to the keys and values.
- [`weakToStrongObjects()`](nsmaptable/weaktostrongobjects().md) — Returns a new map table object which has weak references to the keys and strong references to the values.
- [`strongToWeakObjects()`](nsmaptable/strongtoweakobjects().md) — Returns a new map table object which has strong references to the keys and weak references to the values.
- [`weakToWeakObjects()`](nsmaptable/weaktoweakobjects().md) — Returns a new map table object which has weak references to the keys and values.
- [`NSMapTableOptions`](nsmaptableoptions.md) — Constants used as components in a bitfield to specify the behavior of elements (keys and values) in an `NSMapTable` object.

### Accessing Content

- [`object(forKey:)`](nsmaptable/object(forkey_)~d522e8.md) — Returns a the value associated with a given key.
- [`keyEnumerator()`](nsmaptable/keyenumerator().md) — Returns an enumerator object that lets you access each key in the map table.
- [`objectEnumerator()`](nsmaptable/objectenumerator().md) — Returns an enumerator object that lets you access each value in the map table.
- [`count`](nsmaptable/count.md) — The number of key-value pairs in the map table.

### Manipulating Content

- [`setObject(_:forKey:)`](nsmaptable/setobject(__forkey_)~4e79f7.md) — Adds a given key-value pair to the map table.
- [`removeObject(forKey:)`](nsmaptable/removeobject(forkey_)~26fb62.md) — Removes a given key and its associated value from the map table.
- [`removeAllObjects()`](nsmaptable/removeallobjects().md) — Empties the map table of its entries.

### Creating a Dictionary Representation

- [`dictionaryRepresentation()`](nsmaptable/dictionaryrepresentation().md) — Returns a dictionary representation of the map table.

### Accessing Pointer Functions

- [`keyPointerFunctions`](nsmaptable/keypointerfunctions.md) — The pointer functions the map table uses to manage keys.
- [`valuePointerFunctions`](nsmaptable/valuepointerfunctions.md) — The pointer functions the map table uses to manage values.
- [`NSPointerFunctions`](nspointerfunctions.md) — An instance of `NSPointerFunctions` defines callout functions appropriate for managing a pointer reference held somewhere else.

### Deprecated

- [Legacy Map Table Implementation](legacy-map-table-implementation.md)

### Initializers

- [`init(coder:)`](nsmaptable/init(coder_)~4dd5ba.md)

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
- [`NSHashTable`](nshashtable.md) — A collection similar to a set, but with broader range of available memory semantics.
