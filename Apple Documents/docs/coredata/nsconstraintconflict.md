---
title: "NSConstraintConflict"
path: /documentation/coredata/nsconstraintconflict
url: https://developer.apple.com/documentation/coredata/nsconstraintconflict
kind: class
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSConstraintConflict

*Class*

An encapsulation of conflicts that occur during an attempt to save a managed object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSConstraintConflict
```

## Overview

A constraint conflict occurs when your data model is using unique constraints and one or more managed objects are violating that constraint.

When this error occurs, the error instance can be interrogated to determine which instance of [`NSManagedObject`](nsmanagedobject.md) is violating the constraint and which property on the [`NSManagedObject`](nsmanagedobject.md) instance is in violation.

## Topics

### Initializing a Conflict

- [`init(constraint:database:databaseSnapshot:conflicting:conflictingSnapshots:)`](nsconstraintconflict/init(constraint_database_databasesnapshot_conflicting_conflictingsnapshots_)~317919.md) — Initializes a constraint conflict.

### Inspecting a Conflict

- [`conflictingObjects`](nsconstraintconflict/conflictingobjects.md) — The managed objects that are in conflict.
- [`conflictingSnapshots`](nsconstraintconflict/conflictingsnapshots.md) — The original property values of objects in violation of the constraint.
- [`constraint`](nsconstraintconflict/constraint.md) — The constraint that has been violated.
- [`constraintValues`](nsconstraintconflict/constraintvalues.md) — The values that the conflicting objects had when the conflict was created.
- [`databaseObject`](nsconstraintconflict/databaseobject.md) — The object whose database row is using constraint values.
- [`databaseSnapshot`](nsconstraintconflict/databasesnapshot.md) — The values currently stored in the database.

### Initializers

- [`init(constraint:databaseObject:databaseSnapshot:conflictingObjects:conflictingSnapshots:)`](nsconstraintconflict/init(constraint_databaseobject_databasesnapshot_conflictingobjects_conflictingsnapshots_)~60cc01.md)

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

- [`NSMergeConflict`](nsmergeconflict.md) — An encapsulation of conflicts that occur during an attempt to save changes in a managed object context.
- [`NSMergePolicy`](nsmergepolicy.md) — A policy object that you use to resolve conflicts between the persistent store and in-memory versions of managed objects.
- [`NSQueryGenerationToken`](nsquerygenerationtoken.md) — A token that indicates which generation of the persistent store is being accessed.
