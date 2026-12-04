---
title: "CKSyncEngineRecordZoneChangeBatch"
path: /documentation/cloudkit/cksyncenginerecordzonechangebatch
url: https://developer.apple.com/documentation/cloudkit/cksyncenginerecordzonechangebatch
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineRecordZoneChangeBatch

*Class*

An object that contains the record changes for a single send operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEngineRecordZoneChangeBatch : NSObject
```

## Topics

### Creating a batch

- [`initWithPendingChanges:recordProvider:`](cksyncenginerecordzonechangebatch/initwithpendingchanges_recordprovider_~9aaf2f.md) — Creates a batch of records to modify using the provided record zone changes.
- [`CKSyncEnginePendingRecordZoneChange`](cksyncenginependingrecordzonechange.md) — An object that describes an unsent record modification.
- [`initWithRecordsToSave:recordIDsToDelete:atomicByZone:`](cksyncenginerecordzonechangebatch/initwithrecordstosave_recordidstodelete_atomicbyzone_~07a78f.md) — Creates a batch of records to modify.

### Managing atomicity

- [`atomicByZone`](cksyncenginerecordzonechangebatch/atomicbyzone.md) — A Boolean value that determines whether CloudKit modifies records atomically by record zone.

### Managing the records

- [`recordIDsToDelete`](cksyncenginerecordzonechangebatch/recordidstodelete.md) — The unique identifiers of the records to delete.
- [`recordsToSave`](cksyncenginerecordzonechangebatch/recordstosave.md) — The records to save.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Sending changes

- [`syncEngine:nextRecordZoneChangeBatchForContext:`](cksyncenginedelegate-3c38p/syncengine_nextrecordzonechangebatchforcontext_~419b29.md) — Asks the delegate to provide the next set of record changes to send to the server.
- [`CKSyncEngineSendChangesContext`](cksyncenginesendchangescontext.md) — The context of an attempt to send changes to the server.
