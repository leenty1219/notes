---
title: "CKSyncEnginePendingZoneSave"
path: /documentation/cloudkit/cksyncenginependingzonesave
url: https://developer.apple.com/documentation/cloudkit/cksyncenginependingzonesave
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEnginePendingZoneSave

*Class*

An object that describes an unsent record zone modification.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEnginePendingZoneSave : CKSyncEnginePendingDatabaseChange
```

## Topics

### Creating a pending zone save

- [`initWithZone:`](cksyncenginependingzonesave/initwithzone_~fed39e.md) — Creates a pending zone save for the specified record zone.

### Identifying the record zone

- [`zone`](cksyncenginependingzonesave/zone.md) — The record zone to save.

## Relationships

### Inherits From

- [`CKSyncEnginePendingDatabaseChange`](cksyncenginependingdatabasechange.md) — An object that describes an unsent database modification.

## See Also

### Modifying pending changes

- [`addPendingDatabaseChanges:`](cksyncenginestate/addpendingdatabasechanges_~49d179.md) — Adds the specified database changes to the state.
- [`removePendingDatabaseChanges:`](cksyncenginestate/removependingdatabasechanges_~813ea4.md) — Removes the specified database changes from the state.
- [`CKSyncEnginePendingZoneDelete`](cksyncenginependingzonedelete.md) — An object that describes an unsent record zone deletion.
- [`CKSyncEnginePendingDatabaseChange`](cksyncenginependingdatabasechange.md) — An object that describes an unsent database modification.
- [`addPendingRecordZoneChanges:`](cksyncenginestate/addpendingrecordzonechanges_~b420f8.md) — Adds the specified record zone changes to the state.
- [`removePendingRecordZoneChanges:`](cksyncenginestate/removependingrecordzonechanges_~0c2c77.md) — Removes the specified record zone changes from the state.
- [`CKSyncEnginePendingRecordZoneChange`](cksyncenginependingrecordzonechange.md) — An object that describes an unsent record modification.
