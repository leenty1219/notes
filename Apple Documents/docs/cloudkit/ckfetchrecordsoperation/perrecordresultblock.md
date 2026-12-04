---
title: "perRecordResultBlock"
path: /documentation/cloudkit/ckfetchrecordsoperation/perrecordresultblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordsoperation/perrecordresultblock
kind: property
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# perRecordResultBlock

*Instance Property*

The closure to execute when a record becomes available.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
var perRecordResultBlock: ((CKRecord.ID, Result<CKRecord, any Error>) -> Void)? { get set }
```

## Discussion

This property is a closure that returns no value and has the following parameters:

- The ID of the record.
- A [`Result`](../../swift/result.md) that contains either a retrieved record, or an error that describes why CloudKit can’t retrieve the record.

The fetch operation executes this closure once for each record ID in the [`recordIDs`](recordids.md) property. Each time the closure executes, it executes serially with respect to the other progress closures of the operation.

If you intend to use this closure to process results, set it before you execute the operation or submit the operation to a queue.
