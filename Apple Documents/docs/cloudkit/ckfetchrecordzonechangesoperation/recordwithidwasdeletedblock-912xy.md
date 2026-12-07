---
title: "recordWithIDWasDeletedBlock"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/recordwithidwasdeletedblock-912xy
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/recordwithidwasdeletedblock-912xy
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# recordWithIDWasDeletedBlock

*Instance Property*

The block to execute when a record no longer exists.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
@property (nonatomic, copy, nullable) void (^recordWithIDWasDeletedBlock)(CKRecordID *recordID, CKRecordType recordType);
```

## Discussion

The block returns no value and takes the following parameters:

- **`recordID`**: The deleted record’s ID.
- **`recordType`**: The deleted record’s type.

The operation executes this block once for each record the server deletes after the previous change token. Each time the block executes, it executes serially with respect to the other blocks of the operation. If there aren’t any record deletions, this block doesn’t execute.

Set this property before you execute the operation or submit it to a queue.

## See Also

### Processing the Zone Change Operation Results

- [`recordChangedBlock`](recordchangedblock.md) — The closure to execute with the contents of a changed record. *(deprecated)*
- [`recordZoneChangeTokensUpdatedBlock`](recordzonechangetokensupdatedblock.md) — The closure to execute when the change token updates.
- [`recordZoneFetchCompletionBlock`](recordzonefetchcompletionblock.md) — The closure to execute when a record zone’s fetch finishes. *(deprecated)*
- [`fetchRecordZoneChangesCompletionBlock`](fetchrecordzonechangescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
