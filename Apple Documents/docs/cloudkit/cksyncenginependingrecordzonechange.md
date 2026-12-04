---
title: "CKSyncEnginePendingRecordZoneChange"
path: /documentation/cloudkit/cksyncenginependingrecordzonechange
url: https://developer.apple.com/documentation/cloudkit/cksyncenginependingrecordzonechange
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEnginePendingRecordZoneChange

*Class*

An object that describes an unsent record modification.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEnginePendingRecordZoneChange : NSObject
```

## Topics

### Creating a record zone change

- [`initWithRecordID:type:`](cksyncenginependingrecordzonechange/initwithrecordid_type_~7e064b.md) — Creates a record zone change of the specified type for the given record.

### Accessing the modified record

- [`recordID`](cksyncenginependingrecordzonechange/recordid.md) — The identifier of the modified record.
- [`type`](cksyncenginependingrecordzonechange/type.md) — The type of change to make.
- [`CKSyncEnginePendingRecordZoneChangeType`](cksyncenginependingrecordzonechangetype.md) — A type of change in a record zone that needs to be sent to the server.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Modifying pending changes

- [`addPendingDatabaseChanges:`](cksyncenginestate/addpendingdatabasechanges_~49d179.md) — Adds the specified database changes to the state.
- [`removePendingDatabaseChanges:`](cksyncenginestate/removependingdatabasechanges_~813ea4.md) — Removes the specified database changes from the state.
- [`CKSyncEnginePendingZoneDelete`](cksyncenginependingzonedelete.md) — An object that describes an unsent record zone deletion.
- [`CKSyncEnginePendingZoneSave`](cksyncenginependingzonesave.md) — An object that describes an unsent record zone modification.
- [`CKSyncEnginePendingDatabaseChange`](cksyncenginependingdatabasechange.md) — An object that describes an unsent database modification.
- [`addPendingRecordZoneChanges:`](cksyncenginestate/addpendingrecordzonechanges_~b420f8.md) — Adds the specified record zone changes to the state.
- [`removePendingRecordZoneChanges:`](cksyncenginestate/removependingrecordzonechanges_~0c2c77.md) — Removes the specified record zone changes from the state.
