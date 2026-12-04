---
title: "NSMergeConflict"
path: /documentation/coredata/nsmergeconflict
url: https://developer.apple.com/documentation/coredata/nsmergeconflict
kind: class
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMergeConflict

*Class*

An encapsulation of conflicts that occur during an attempt to save changes in a managed object context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSMergeConflict
```

## Overview

A conflict can occur in two situations:

- Between the managed object context and its in-memory cached state at the persistent store coordinator layer.
- Between the cached state at the persistent store coordinator layer and the external store (file, database, and so forth). In this case, the merge conflict has a cached snapshot and a persisted snapshot.  The source object is also provided as a convenience, but it is not directly involved in the conflict.

Snapshot dictionaries include values for all attributes and to-one relationships, but not to-many relationships. Relationship values are `NSManagedObjectID` references. To-many relationships must be pulled from the persistent store as needed.

## Topics

### Initializing a Merge Conflict

- [`init(source:newVersion:oldVersion:cachedSnapshot:persistedSnapshot:)`](nsmergeconflict/init(source_newversion_oldversion_cachedsnapshot_persistedsnapshot_)~e37951.md) — Initializes a merge conflict.

### Accessing Merge Conflict Details

- [`sourceObject`](nsmergeconflict/sourceobject.md) — The source object for the conflict.
- [`objectSnapshot`](nsmergeconflict/objectsnapshot.md) — A dictionary containing the values of the source object.
- [`cachedSnapshot`](nsmergeconflict/cachedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store coordinator layer.
- [`persistedSnapshot`](nsmergeconflict/persistedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store.
- [`newVersionNumber`](nsmergeconflict/newversionnumber.md) — The new version number for the change.
- [`oldVersionNumber`](nsmergeconflict/oldversionnumber.md) — The old version number for the change.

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
- [`NSMergePolicy`](nsmergepolicy.md) — A policy object that you use to resolve conflicts between the persistent store and in-memory versions of managed objects.
- [`NSQueryGenerationToken`](nsquerygenerationtoken.md) — A token that indicates which generation of the persistent store is being accessed.
