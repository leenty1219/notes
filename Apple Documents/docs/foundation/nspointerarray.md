---
title: "NSPointerArray"
path: /documentation/foundation/nspointerarray
url: https://developer.apple.com/documentation/foundation/nspointerarray
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSPointerArray

*Class*

A collection similar to an array, but with a broader range of available memory semantics.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSPointerArray
```

## Overview

The pointer array class is modeled after [`NSArray`](nsarray.md), but can also hold `nil` values. You can insert or remove `nil` values which contribute to the array’s [`count`](nspointerarray/count.md).

A pointer array can be initialized to maintain strong or weak references to objects, or according to any of the memory or personality options defined by [`NSPointerFunctions.Options`](nspointerfunctions/options.md).

The [`NSCopying`](nscopying.md) and [`NSCoding`](nscoding.md) protocols are applicable only when a pointer array is initialized to maintain strong or weak references to objects.

When enumerating a pointer array with [`NSFastEnumeration`](nsfastenumeration.md) using `for...in`, the loop will yield any `nil` values present in the array. See [Fast Enumeration Makes It Easy to Enumerate a Collection](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ProgrammingWithObjectiveC/FoundationTypesandCollections/FoundationTypesandCollections.html#//apple_ref/doc/uid/TP40011210-CH7-SW30) in [Programming with Objective-C](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ProgrammingWithObjectiveC/Introduction/Introduction.html#//apple_ref/doc/uid/TP40011210) for more information.

### Subclassing Notes

`NSPointerArray` is not suitable for subclassing.

## Topics

### Creating and Initializing a New Pointer Array

- [`init(options:)`](nspointerarray/init(options_)~c06e43.md) — Initializes the receiver to use the given options.
- [`init(pointerFunctions:)`](nspointerarray/init(pointerfunctions_)~3c3899.md) — Initializes the receiver to use the given functions.
- [`strongObjects()`](nspointerarray/strongobjects().md) — Returns a new pointer array that maintains strong references to its elements.
- [`weakObjects()`](nspointerarray/weakobjects().md) — Returns a new pointer array that maintains weak references to its elements.

### Managing the Collection

- [`count`](nspointerarray/count.md) — The number of elements in the receiver.
- [`allObjects`](nspointerarray/allobjects.md) — All the objects in the receiver.
- [`pointer(at:)`](nspointerarray/pointer(at_)~880492.md) — Returns the pointer at a given index.
- [`addPointer(_:)`](nspointerarray/addpointer(__)~610962.md) — Adds a given pointer to the receiver.
- [`removePointer(at:)`](nspointerarray/removepointer(at_)~b6b169.md) — Removes the pointer at a given index.
- [`insertPointer(_:at:)`](nspointerarray/insertpointer(__at_)~c8c572.md) — Inserts a pointer at a given index.
- [`replacePointer(at:withPointer:)`](nspointerarray/replacepointer(at_withpointer_)~344ecb.md) — Replaces the pointer at a given index.
- [`compact()`](nspointerarray/compact().md) — Removes `NULL` values from the receiver.

### Getting the Pointer Functions

- [`pointerFunctions`](nspointerarray/pointerfunctions.md) — The functions in use by the receiver.
- [`NSPointerFunctions`](nspointerfunctions.md) — An instance of `NSPointerFunctions` defines callout functions appropriate for managing a pointer reference held somewhere else.

### Initializers

- [`init(coder:)`](nspointerarray/init(coder_)~4dd5ba.md)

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

- [`NSMapTable`](nsmaptable.md) — A collection similar to a dictionary, but with a broader range of available memory semantics.
- [`NSHashTable`](nshashtable.md) — A collection similar to a set, but with broader range of available memory semantics.
