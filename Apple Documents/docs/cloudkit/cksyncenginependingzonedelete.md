---
title: "CKSyncEnginePendingZoneDelete"
path: /documentation/cloudkit/cksyncenginependingzonedelete
url: https://developer.apple.com/documentation/cloudkit/cksyncenginependingzonedelete
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEnginePendingZoneDelete

*Class*

An object that describes an unsent record zone deletion.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEnginePendingZoneDelete : CKSyncEnginePendingDatabaseChange
```

## Topics

### Creating a pending zone delete

- [`initWithZoneID:`](cksyncenginependingzonedelete/initwithzoneid_~206307.md) — Creates a pending zone delete for the specified record zone identifier.

## Relationships

### Inherits From

- [`CKSyncEnginePendingDatabaseChange`](cksyncenginependingdatabasechange.md) — An object that describes an unsent database modification.

## See Also

### Modifying pending changes

- [`addPendingDatabaseChanges:`](cksyncenginestate/addpendingdatabasechanges_~49d179.md) — Adds the specified database changes to the state.
- [`removePendingDatabaseChanges:`](cksyncenginestate/removependingdatabasechanges_~813ea4.md) — Removes the specified database changes from the state.
- [`CKSyncEnginePendingZoneSave`](cksyncenginependingzonesave.md) — An object that describes an unsent record zone modification.
- [`CKSyncEnginePendingDatabaseChange`](cksyncenginependingdatabasechange.md) — An object that describes an unsent database modification.
- [`addPendingRecordZoneChanges:`](cksyncenginestate/addpendingrecordzonechanges_~b420f8.md) — Adds the specified record zone changes to the state.
- [`removePendingRecordZoneChanges:`](cksyncenginestate/removependingrecordzonechanges_~0c2c77.md) — Removes the specified record zone changes from the state.
- [`CKSyncEnginePendingRecordZoneChange`](cksyncenginependingrecordzonechange.md) — An object that describes an unsent record modification.
