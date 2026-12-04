---
title: "save(_:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/save(_:completionhandler:)-3tatz
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/save(_:completionhandler:)-3tatz
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# save(_:completionHandler:)

*Instance Method*

Saves a specific record.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func save(_ record: CKRecord, completionHandler: @escaping @Sendable (CKRecord?, (any Error)?) -> Void)
```

## Parameters

- `record`: The record to save.
- `completionHandler`: The closure to execute after CloudKit saves the record.

## Discussion

The completion handler takes the following parameters:

- The saved record (as it appears on the server), or `nil` if there’s an error.
- An error if a problem occurs, or `nil` if CloudKit successfully saves the record.

The save succeeds only when the specified record is new, or is a more recent version than the one on the server.

For information on a more convenient way to save records, see [`modifyRecords(saving:deleting:savePolicy:atomically:)`](modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md).

## See Also

### Modifying Records

- [`modifyRecords(saving:deleting:savePolicy:atomically:)`](modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md) — Modifies the specified records and returns the results to an awaiting caller.
- [`modifyRecords(saving:deleting:savePolicy:atomically:completionHandler:)`](modifyrecords(saving_deleting_savepolicy_atomically_completionhandler_)~1dc9cf.md) — Modifies the specified records and delivers the results to a completion handler.
- [`CKModifyRecordsOperation.RecordSavePolicy`](../ckmodifyrecordsoperation/recordsavepolicy.md) — Constants that indicate which policy to apply when saving records.
- [`delete(withRecordID:completionHandler:)`](delete(withrecordid_completionhandler_)~9f6253.md) — Deletes a specific record.
