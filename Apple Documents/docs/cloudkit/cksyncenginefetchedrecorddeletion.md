---
title: "CKSyncEngineFetchedRecordDeletion"
path: /documentation/cloudkit/cksyncenginefetchedrecorddeletion
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchedrecorddeletion
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineFetchedRecordDeletion

*Class*

An object that describes the deletion of an individual record.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEngineFetchedRecordDeletion : NSObject
```

## Topics

### Understanding the deletion

- [`recordID`](cksyncenginefetchedrecorddeletion/recordid.md) — The deleted record’s unique identifier.
- [`recordType`](cksyncenginefetchedrecorddeletion/recordtype.md) — The record type of the deleted record.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Accessing changes

- [`deletions`](cksyncenginefetchedrecordzonechangesevent/deletions.md) — The fetched record deletions.
- [`modifications`](cksyncenginefetchedrecordzonechangesevent/modifications.md) — The fetched record modifications.
