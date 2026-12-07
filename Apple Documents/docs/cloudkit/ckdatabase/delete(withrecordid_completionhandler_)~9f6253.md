---
title: "delete(withRecordID:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/delete(withrecordid:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/delete(withrecordid:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# delete(withRecordID:completionHandler:)

*Instance Method*

Deletes a specific record.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func delete(withRecordID recordID: CKRecord.ID, completionHandler: @escaping @Sendable (CKRecord.ID?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func delete(withRecordID recordID: CKRecord.ID) async throws -> CKRecord.ID
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `recordID`: The identifier of the record to delete.
- `completionHandler`: The closure to execute after CloudKit deletes the record.

## Discussion

The completion handler takes the following parameters:

- The identifier of the deleted record, or `nil` if there’s an error.
- An error if a problem occurs, or `nil` if CloudKit successfully deletes the record.

Deleting a record may cause additional deletions if other records in the database reference the deleted record. CloudKit doesn’t provide the identifiers of any additional records it deletes.

For information on a more convenient way to delete records, see [`modifyRecords(saving:deleting:savePolicy:atomically:)`](modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md).

## See Also

### Modifying Records

- [`modifyRecords(saving:deleting:savePolicy:atomically:)`](modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md) — Modifies the specified records and returns the results to an awaiting caller.
- [`modifyRecords(saving:deleting:savePolicy:atomically:completionHandler:)`](modifyrecords(saving_deleting_savepolicy_atomically_completionhandler_)~1dc9cf.md) — Modifies the specified records and delivers the results to a completion handler.
- [`CKModifyRecordsOperation.RecordSavePolicy`](../ckmodifyrecordsoperation/recordsavepolicy.md) — Constants that indicate which policy to apply when saving records.
- [`save(_:completionHandler:)`](save(__completionhandler_)-3tatz~000675.md) — Saves a specific record.
