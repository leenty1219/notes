---
title: "NSMergePolicy"
path: /documentation/coredata/nsmergepolicy
url: https://developer.apple.com/documentation/coredata/nsmergepolicy
kind: class
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMergePolicy

*Class*

A policy object that you use to resolve conflicts between the persistent store and in-memory versions of managed objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSMergePolicy
```

## Overview

A conflict is a mismatch between state held at two different layers in the Core Data stack. A conflict can arise when you save a managed object context and you have stale data at another layer. There are two places in which a conflict may occur:

- Between the managed object context layer and its in-memory cached state at the persistent store coordinator layer.
- Between the cached state at the persistent store coordinator and the external store (file, database, and so forth).

Conflicts are represented by instances of [`NSMergeConflict`](nsmergeconflict.md).

## Topics

### Getting a Merge Policy

- [`init(merge:)`](nsmergepolicy/init(merge_)~97b08b.md) — Returns a merge policy initialized with a given policy type.
- [`mergeType`](nsmergepolicy/mergetype.md) — The merge type.

### Resolving a Conflict

- [`resolve(mergeConflicts:)`](nsmergepolicy/resolve(mergeconflicts_)~8b4f60.md) — Resolves the conflicts in a given list.
- [`resolve(constraintConflicts:)`](nsmergepolicy/resolve(constraintconflicts_)~d19eb1.md) — Resolves the conflicts in a given list.
- [`resolve(optimisticLockingConflicts:)`](nsmergepolicy/resolve(optimisticlockingconflicts_)~a8ad56.md) — Resolves the conflicts in a given list.

### Defining Merge Policies

- [`error`](nsmergepolicy/error.md) — The default merge policy for all managed object contexts.
- [`mergeByPropertyStoreTrump`](nsmergepolicy/mergebypropertystoretrump.md) — A property-based merge policy that applies external changes.
- [`mergeByPropertyObjectTrump`](nsmergepolicy/mergebypropertyobjecttrump.md) — A property-based merge policy that applies in-memory changes.
- [`overwrite`](nsmergepolicy/overwrite.md) — A merge policy that overwrites the entire stored object.
- [`rollback`](nsmergepolicy/rollback.md) — A merge policy that discards unsaved changes.
- [Merge Policies](merge-policies.md) — Define standard ways to handle conflicts during a save operation.

### Initializers

- [`init(mergeType:)`](nsmergepolicy/init(mergetype_)~3c2394.md)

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

### Conflict Management

- [`NSConstraintConflict`](nsconstraintconflict.md) — An encapsulation of conflicts that occur during an attempt to save a managed object.
- [`NSMergeConflict`](nsmergeconflict.md) — An encapsulation of conflicts that occur during an attempt to save changes in a managed object context.
- [`NSQueryGenerationToken`](nsquerygenerationtoken.md) — A token that indicates which generation of the persistent store is being accessed.
