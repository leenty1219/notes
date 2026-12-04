---
title: "modifyRecords(saving:deleting:savePolicy:atomically:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/modifyrecords(saving:deleting:savepolicy:atomically:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/modifyrecords(saving:deleting:savepolicy:atomically:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# modifyRecords(saving:deleting:savePolicy:atomically:completionHandler:)

*Instance Method*

Modifies the specified records and delivers the results to a completion handler.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency func modifyRecords(saving recordsToSave: [CKRecord], deleting recordIDsToDelete: [CKRecord.ID], savePolicy: CKModifyRecordsOperation.RecordSavePolicy = .ifServerRecordUnchanged, atomically: Bool = true, completionHandler: @escaping @Sendable (Result<(saveResults: [CKRecord.ID : Result<CKRecord, any Error>], deleteResults: [CKRecord.ID : Result<Void, any Error>]), any Error>) -> Void)
```

## Parameters

- `recordsToSave`: The records to save.
- `recordIDsToDelete`: The identifiers of the records to permanently delete.
- `savePolicy`: The policy to use when modifying existing records. For possible values, see [`CKModifyRecordsOperation.RecordSavePolicy`](../ckmodifyrecordsoperation/recordsavepolicy.md).
- `atomically`: If [`true`](../../swift/true.md), the entire operation fails if CloudKit can’t modify one or more of the specified records; otherwise, CloudKit reports individual failures in the returned tuple. Atomic changes are only applicable in record zones that have the [`atomic`](../ckrecordzone/capabilities-swift.struct/atomic.md) capability.
- `completionHandler`: The closure to execute after CloudKit processes the changes.

## Discussion

The completion handler takes a single [`Result`](../../swift/result.md) parameter that contains either a tuple, or an error if the request fails. For example, when the network is unavailable or the device doesn’t have an active iCloud account, or when `atomically` is [`true`](../../swift/true.md) and one or more of the specified changes fail.

When present, the tuple contains the following named elements:

- **`saveResults`**: A dictionary of saved records. The dictionary uses the identifiers of the records you specify in `recordsToSave` as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either the corresponding modified record (as it appears on the server), or an error that describes why CloudKit can’t modify that record.
- **`deleteResults`**: A dictionary of deleted records. The dictionary uses the identifiers you specify in `recordIDsToDelete` as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either [`Void`](../../swift/void.md) to indicate a successful deletion, or an error that describes why CloudKit can’t delete that record.

Deleting records may cause additional deletions if other records in the database reference the deleted records. CloudKit doesn’t provide the identifiers of any additional records it deletes. For information on a more configurable way to modify records, see [`CKModifyRecordsOperation`](../ckmodifyrecordsoperation.md).

## See Also

### Modifying Records

- [`modifyRecords(saving:deleting:savePolicy:atomically:)`](modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md) — Modifies the specified records and returns the results to an awaiting caller.
- [`CKModifyRecordsOperation.RecordSavePolicy`](../ckmodifyrecordsoperation/recordsavepolicy.md) — Constants that indicate which policy to apply when saving records.
- [`save(_:completionHandler:)`](save(__completionhandler_)-3tatz~000675.md) — Saves a specific record.
- [`delete(withRecordID:completionHandler:)`](delete(withrecordid_completionhandler_)~9f6253.md) — Deletes a specific record.
