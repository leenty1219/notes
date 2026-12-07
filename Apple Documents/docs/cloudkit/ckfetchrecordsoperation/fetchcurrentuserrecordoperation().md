---
title: "fetchCurrentUserRecordOperation()"
path: /documentation/cloudkit/ckfetchrecordsoperation/fetchcurrentuserrecordoperation()
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordsoperation/fetchcurrentuserrecordoperation()
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# fetchCurrentUserRecordOperation()

*Type Method*

Returns a fetch operation for retrieving the current user record.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class func fetchCurrentUserRecordOperation() -> Self
```

## Discussion

The returned operation object searches for the single record that corresponds to the current user record. You must associate at least one progress handler with the operation object (excluding the completion handler) to process the results.
