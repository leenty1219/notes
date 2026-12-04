---
title: "recordWithIDWasDeletedBlock"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/recordwithidwasdeletedblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/recordwithidwasdeletedblock
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# recordWithIDWasDeletedBlock

*Instance Property*

The block to execute with the ID of a deleted record.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
var recordWithIDWasDeletedBlock: ((CKRecord.ID) -> Void)? { get set }
```

## Discussion

The block returns no value and takes the following parameters:

- **`recordID`**: The ID of the deleted record.

The operation object executes this block once for each record the server deletes in the record zone after the previous fetch request. Each time the block executes, it executes serially with respect to the other progress blocks of the operation. If there aren’t any deleted records, this block doesn’t execute.

If you intend to use this block to process results, set it before executing the operation or submitting it to a queue.

## See Also

### Processing the Fetch Record Changes Results

- [`recordChangedBlock`](recordchangedblock.md) — The block to execute with the contents of a changed record. *(deprecated)*
- [`fetchRecordChangesCompletionBlock`](fetchrecordchangescompletionblock.md) — The block to execute when the system finishes processing all changes. *(deprecated)*
