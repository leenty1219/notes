---
title: "recordChangedBlock"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/recordchangedblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/recordchangedblock
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# recordChangedBlock

*Instance Property*

The block to execute with the contents of a changed record.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
var recordChangedBlock: ((CKRecord) -> Void)? { get set }
```

## Discussion

The block returns no value and takes the following parameters:

- **`record`**: The changed record. If you specify a value for the [`desiredKeys`](desiredkeys.md) property, the record only contains the fields in the [`desiredKeys`](desiredkeys.md) property.

The operation object executes this block once for each record in the zone with changes since the previous fetch request. Each time the block executes, it executes serially with respect to the other progress blocks of the operation. If no records change, the block doesn’t execute.

If you intend to use this block to process results, set it before executing the operation or submitting it to a queue.

## See Also

### Processing the Fetch Record Changes Results

- [`recordWithIDWasDeletedBlock`](recordwithidwasdeletedblock.md) — The block to execute with the ID of a deleted record. *(deprecated)*
- [`fetchRecordChangesCompletionBlock`](fetchrecordchangescompletionblock.md) — The block to execute when the system finishes processing all changes. *(deprecated)*
