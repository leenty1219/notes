---
title: "CKSyncEnginePendingDatabaseChange"
path: /documentation/cloudkit/cksyncenginependingdatabasechange
url: https://developer.apple.com/documentation/cloudkit/cksyncenginependingdatabasechange
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEnginePendingDatabaseChange

*Class*

An object that describes an unsent database modification.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEnginePendingDatabaseChange : NSObject
```

## Topics

### Understanding the change

- [`type`](cksyncenginependingdatabasechange/type.md) — The type of database change.
- [`CKSyncEnginePendingDatabaseChangeType`](cksyncenginependingdatabasechangetype.md) — Describes the type of a pending database change.
- [`zoneID`](cksyncenginependingdatabasechange/zoneid.md) — The identifier of the record zone to change.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CKSyncEnginePendingZoneDelete`](cksyncenginependingzonedelete.md) — An object that describes an unsent record zone deletion.
- [`CKSyncEnginePendingZoneSave`](cksyncenginependingzonesave.md) — An object that describes an unsent record zone modification.

## See Also

### Modifying pending changes

- [`addPendingDatabaseChanges:`](cksyncenginestate/addpendingdatabasechanges_~49d179.md) — Adds the specified database changes to the state.
- [`removePendingDatabaseChanges:`](cksyncenginestate/removependingdatabasechanges_~813ea4.md) — Removes the specified database changes from the state.
- [`CKSyncEnginePendingZoneDelete`](cksyncenginependingzonedelete.md) — An object that describes an unsent record zone deletion.
- [`CKSyncEnginePendingZoneSave`](cksyncenginependingzonesave.md) — An object that describes an unsent record zone modification.
- [`addPendingRecordZoneChanges:`](cksyncenginestate/addpendingrecordzonechanges_~b420f8.md) — Adds the specified record zone changes to the state.
- [`removePendingRecordZoneChanges:`](cksyncenginestate/removependingrecordzonechanges_~0c2c77.md) — Removes the specified record zone changes from the state.
- [`CKSyncEnginePendingRecordZoneChange`](cksyncenginependingrecordzonechange.md) — An object that describes an unsent record modification.
