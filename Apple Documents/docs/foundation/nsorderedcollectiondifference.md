---
title: "NSOrderedCollectionDifference"
path: /documentation/foundation/nsorderedcollectiondifference
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifference
kind: class
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSOrderedCollectionDifference

*Class*

An object representing the difference between two ordered collections.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class NSOrderedCollectionDifference
```

## Overview

Use [`differenceFromArray:`](nsarray/differencefromarray_~2b1469.md) or one of its variations to get an instance of [`NSOrderedCollectionDifference`](nsorderedcollectiondifference.md), which represents the difference between two ordered collections.

For example, the following sample compares two arrays of strings to create a difference that represents the changes:

```objc
NSArray *original = @[@"Red", @"Green", @"Blue"];
NSArray *modified = @[@"Red", @"Blue", @"Green"];

NSOrderedCollectionDifference *diff = [original differenceFromArray:modified];

// diff.hasChanges == TRUE
// diff.insertions.count == 1
// diff.removals.count == 1

```

## Topics

### Accessing Changes

- [`hasChanges`](nsorderedcollectiondifference/haschanges.md) — A Boolean value that indicates if the difference has changes.
- [`insertions`](nsorderedcollectiondifference/insertions.md) — A collection of insertion change objects.
- [`removals`](nsorderedcollectiondifference/removals.md) — A collection of removal change objects.
- [`NSOrderedCollectionChange`](nsorderedcollectionchange.md) — An object that represents an indexed change within an ordered collection.
- [`NSCollectionChangeType`](nscollectionchangetype.md) — The type of change represented in computing the difference of an ordered collection.

### Inverting a Difference Object

- [`inverse()`](nsorderedcollectiondifference/inverse().md) — Calculate the difference between two objects in the reverse direction of comparison.

### Creating a Collection Difference Object

- [`init(changes:)`](nsorderedcollectiondifference/init(changes_)~5aa104.md) — Creates an ordered collection difference using an array of ordered collection changes.
- [`init(insert:insertedObjects:remove:removedObjects:)`](nsorderedcollectiondifference/init(insert_insertedobjects_remove_removedobjects_)~14966b.md) — Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices.
- [`init(insert:insertedObjects:remove:removedObjects:additionalChanges:)`](nsorderedcollectiondifference/init(insert_insertedobjects_remove_removedobjects_additionalchanges_)~a3e96f.md) — Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices, in addition to an array of ordered collection changes.

### Updating Changes from a Difference Object

- [`transformingChanges(_:)`](nsorderedcollectiondifference/transformingchanges(__)~be49b9.md) — Create a new ordered collection difference by mapping over this difference’s members, processing the change objects with the block provided.

### Initializers

- [`init(insertIndexes:insertedObjects:removeIndexes:removedObjects:)`](nsorderedcollectiondifference/init(insertindexes_insertedobjects_removeindexes_removedobjects_)~3f73df.md)
- [`init(insertIndexes:insertedObjects:removeIndexes:removedObjects:additionalChanges:)`](nsorderedcollectiondifference/init(insertindexes_insertedobjects_removeindexes_removedobjects_additionalchanges_)~0a971a.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Comparing with Another Array

- [`NSOrderedCollectionDifferenceCalculationOptions`](nsorderedcollectiondifferencecalculationoptions.md) — Constants that specify the options to use when creating an ordered collection difference.
