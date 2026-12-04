---
title: "fetchAllRecordZonesOperation()"
path: /documentation/cloudkit/ckfetchrecordzonesoperation/fetchallrecordzonesoperation()
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonesoperation/fetchallrecordzonesoperation()
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# fetchAllRecordZonesOperation()

*Type Method*

Returns an operation for fetching all record zones in the current database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class func fetchAllRecordZonesOperation() -> Self
```

## Discussion

Assign a value to the [`fetchRecordZonesCompletionBlock`](fetchrecordzonescompletionblock.md) property of the operation that this method returns so that you can process the results.
