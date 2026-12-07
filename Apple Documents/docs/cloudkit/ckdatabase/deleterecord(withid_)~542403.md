---
title: "deleteRecord(withID:)"
path: /documentation/cloudkit/ckdatabase/deleterecord(withid:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/deleterecord(withid:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# deleteRecord(withID:)

*Instance Method*

Deletes a specific record.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@discardableResult func deleteRecord(withID recordID: CKRecord.ID) async throws -> CKRecord.ID
```

## Parameters

- `recordID`: The identifier of the record to delete.

## Return Value

The identifier of the deleted record.

## Discussion

Deleting a record may cause additional deletions if other records in the database reference the deleted record. CloudKit doesn’t provide the identifiers of any additional records it deletes. This method throws an error if the request fails, such as when the record doesn’t exist, the network is unavailable or the device doesn’t have an active iCloud account.

For information on a more convenient way to delete records, see [`modifyRecords(saving:deleting:savePolicy:atomically:)`](modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md).
