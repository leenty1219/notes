---
title: "init(recordsToSave:recordIDsToDelete:atomicByZone:)"
path: /documentation/cloudkit/cksyncengine-5sie5/recordzonechangebatch/init(recordstosave:recordidstodelete:atomicbyzone:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/recordzonechangebatch/init(recordstosave:recordidstodelete:atomicbyzone:)
kind: init
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(recordsToSave:recordIDsToDelete:atomicByZone:)

*Initializer*

Creates a batch of records to modify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(recordsToSave: [CKRecord] = [], recordIDsToDelete: [CKRecord.ID] = [], atomicByZone: Bool = false)
```

## Parameters

- `recordsToSave`: The records to save.
- `recordIDsToDelete`: The identifiers of the records to delete.
- `atomicByZone`: A Boolean value that determines whether CloudKit modifies the specified records atomically by record zone.

## Discussion

> **Important**
>
> When using this initializer to create batches, consider the number of records you specify and their combined size. If you specify too many records, or their combined size is too large, the send operation may fail with an error of type [`CKError.Code.limitExceeded`](../../ckerror/code/limitexceeded.md).

## See Also

### Creating a batch

- [`init(pendingChanges:recordProvider:)`](init(pendingchanges_recordprovider_)~c9cbfa.md) — Creates a batch of records to modify using the provided record zone changes.
- [`CKSyncEngine.PendingRecordZoneChange`](../pendingrecordzonechange.md) — Describes an unsent record modification.
