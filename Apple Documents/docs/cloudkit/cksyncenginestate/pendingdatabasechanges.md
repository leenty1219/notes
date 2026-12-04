---
title: "pendingDatabaseChanges"
path: /documentation/cloudkit/cksyncenginestate/pendingdatabasechanges
url: https://developer.apple.com/documentation/cloudkit/cksyncenginestate/pendingdatabasechanges
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# pendingDatabaseChanges

*Instance Property*

A list of database changes that the sync engine has yet to send to the iCloud servers.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (copy, readonly) NSArray<CKSyncEnginePendingDatabaseChange *> * pendingDatabaseChanges;
```

## Discussion

This array contains any pending database changes to send to the iCloud servers. After the sync engine sends those changes, your app’s sync delegate receives an event of type [`CKSyncEngineSentDatabaseChangesEvent`](../cksyncenginesentdatabasechangesevent.md).

The sync engine keeps this list up-to-date while sending changes to the server. For example, when it successfully saves a zone, it will remove that change from this list. If it fails to send a change due to some retryable error (e.g. a network failure), it will keep that change in this list.

Use the [`addPendingDatabaseChanges:`](addpendingdatabasechanges_~49d179.md) and [`removePendingDatabaseChanges:`](removependingdatabasechanges_~813ea4.md) methods to modify the array’s contents.

## See Also

### Accessing pending changes

- [`hasPendingUntrackedChanges`](haspendinguntrackedchanges.md) — A Boolean value that indicates whether there are pending changes that the sync engine is unaware of.
- [`pendingRecordZoneChanges`](pendingrecordzonechanges.md) — A list of record zone changes that the sync engine has yet to send to the iCloud servers.
