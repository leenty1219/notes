---
title: "recordIDs"
path: /documentation/cloudkit/ckfetchrecordsoperation/recordids
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordsoperation/recordids
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# recordIDs

*Instance Property*

The record IDs of the records to fetch.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
var recordIDs: [CKRecord.ID]? { get set }
```

## Discussion

Use this property to view or change the IDs of the records you want to retrieve. If you use the operation that [`fetchCurrentUserRecordOperation()`](fetchcurrentuserrecordoperation().md) returns, CloudKit ignores the contents of this property and sets its value to `nil`.

If you intend to specify a value other than `nil`, do so before you execute the operation or add the operation to a queue. The records you fetch don’t need to be in the same record zone. The record ID for each record provides the zone information that CloudKit needs to fetch the corresponding record.

## See Also

### Configuring a Record Fetch Operation

- [`desiredKeys`](desiredkeys-31bbq.md) — The fields of the records to fetch.
