---
title: "NSOrderedCollectionChange"
path: /documentation/foundation/nsorderedcollectionchange
url: https://developer.apple.com/documentation/foundation/nsorderedcollectionchange
kind: class
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSOrderedCollectionChange

*Class*

An object that represents an indexed change within an ordered collection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class NSOrderedCollectionChange
```

## Overview

An ordered collection change represents changes by adding, removing, or moving objects within an ordered collection. Changes with an associated index indicate a move within the collection.

## Topics

### Creating a Change

- [`init(object:type:index:)`](nsorderedcollectionchange/init(object_type_index_)~eb95d1.md) — Creates a change object that represents inserting or removing an object from an ordered collection at a specific index.
- [`init(object:type:index:associatedIndex:)`](nsorderedcollectionchange/init(object_type_index_associatedindex_)~c655b5.md) — Creates a change object that represents inserting, removing, or moving an object from an ordered collection at a specific index.

### Accessing the Change

- [`changeType`](nsorderedcollectionchange/changetype.md) — The type of change.
- [`index`](nsorderedcollectionchange/index.md) — The index location of the change.
- [`object`](nsorderedcollectionchange/object.md) — An object the change inserts or removes.
- [`associatedIndex`](nsorderedcollectionchange/associatedindex.md) — When this property is set to a value other than [`NSNotFound`](nsnotfound-9t5v2.md), the receiver is one half of a move, and this value is the index of the change’s counterpart of the opposite type in the diff.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Accessing Changes

- [`hasChanges`](nsorderedcollectiondifference/haschanges.md) — A Boolean value that indicates if the difference has changes.
- [`insertions`](nsorderedcollectiondifference/insertions.md) — A collection of insertion change objects.
- [`removals`](nsorderedcollectiondifference/removals.md) — A collection of removal change objects.
- [`NSCollectionChangeType`](nscollectionchangetype.md) — The type of change represented in computing the difference of an ordered collection.
