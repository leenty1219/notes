---
title: "init(recordZoneIDs:)"
path: /documentation/cloudkit/ckfetchrecordzonesoperation/init(recordzoneids:)
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonesoperation/init(recordzoneids:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(recordZoneIDs:)

*Initializer*

Creates an operation for fetching the specified record zones.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(recordZoneIDs zoneIDs: [CKRecordZone.ID])
```

## Parameters

- `zoneIDs`: An array of [`CKRecordZone.ID`](../ckrecordzone/id.md) objects that represents the zones you want to retrieve. If you provide an empty array, you must set the [`recordZoneIDs`](recordzoneids.md) property before you execute the operation.

## Discussion

After creating the operation, assign a value to the [`fetchRecordZonesCompletionBlock`](fetchrecordzonescompletionblock.md) property so you can process the results.

## See Also

### Initializing the Zone Fetch Operation

- [`init()`](init().md) — Creates an empty fetch zones operation.
