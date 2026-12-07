---
title: "NSPointerFunctions"
path: /documentation/foundation/nspointerfunctions
url: https://developer.apple.com/documentation/foundation/nspointerfunctions
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSPointerFunctions

*Class*

An instance of `NSPointerFunctions` defines callout functions appropriate for managing a pointer reference held somewhere else.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSPointerFunctions
```

## Overview

The functions specified by an instance of `NSPointerFunctions` are separated into two clusters—those that define “personality” such as “object” or “C-string”, and those that describe memory management issues such as a memory deallocation function. There are constants for common personalities and memory manager selections (see `Memory and Personality Options`).

[`NSHashTable`](nshashtable.md), [`NSMapTable`](nsmaptable.md), and [`NSPointerArray`](nspointerarray.md) use an `NSPointerFunctions` object to define the acquisition and retention behavior for the pointers they manage. Note, however, that not all combinations of personality and memory management behavior are valid for these collections. The pointer collection objects copy the `NSPointerFunctions` object on input and output, so you cannot usefully subclass `NSPointerFunctions`.

### Subclassing Notes

`NSPointerFunctions` is not suitable for subclassing.

## Topics

### Creating and Initializing an NSPointerFunctions Object

- [`init(options:)`](nspointerfunctions/init(options_)~c06e43.md) — Returns an `NSPointerFunctions` object initialized with the given options.

### Personality Functions

- [`hashFunction`](nspointerfunctions/hashfunction.md) — The hash function.
- [`isEqualFunction`](nspointerfunctions/isequalfunction.md) — The function used to compare pointers.
- [`sizeFunction`](nspointerfunctions/sizefunction.md) — The function used to determine the size of pointers.
- [`descriptionFunction`](nspointerfunctions/descriptionfunction.md) — The function used to describe elements.

### Memory Configuration

- [`acquireFunction`](nspointerfunctions/acquirefunction.md) — The function used to acquire memory.
- [`relinquishFunction`](nspointerfunctions/relinquishfunction.md) — The function used to relinquish memory.
- [`usesStrongWriteBarrier`](nspointerfunctions/usesstrongwritebarrier.md) — Specifies whether, in a garbage collected environment, pointers should be assigned using a strong write barrier. *(deprecated)*
- [`usesWeakReadAndWriteBarriers`](nspointerfunctions/usesweakreadandwritebarriers.md) — Specifies whether, in a garbage collected environment, pointers should use weak read and write barriers. *(deprecated)*

### Constants

- [`NSPointerFunctions.Options`](nspointerfunctions/options.md) — Defines the memory and personality options for an `NSPointerFunctions` object.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Accessing Pointer Functions

- [`pointerFunctions`](nshashtable/pointerfunctions.md) — The pointer functions for the hash table.
