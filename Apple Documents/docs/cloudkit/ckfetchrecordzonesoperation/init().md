---
title: "init()"
path: /documentation/cloudkit/ckfetchrecordzonesoperation/init()
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonesoperation/init()
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init()

*Initializer*

Creates an empty fetch zones operation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init()
```

## Discussion

You must set the [`recordZoneIDs`](recordzoneids.md) property before you execute the operation.

After creating the operation, assign a value to the [`fetchRecordZonesCompletionBlock`](fetchrecordzonescompletionblock.md) property so you can process the results.

## See Also

### Initializing the Zone Fetch Operation

- [`init(recordZoneIDs:)`](init(recordzoneids_)~b2729a.md) — Creates an operation for fetching the specified record zones.
