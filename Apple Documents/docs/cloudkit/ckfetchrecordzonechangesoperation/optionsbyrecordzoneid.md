---
title: "optionsByRecordZoneID"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/optionsbyrecordzoneid
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/optionsbyrecordzoneid
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)"
---

# optionsByRecordZoneID

*Instance Property*

Configuration options for each record zone that the operation retrieves.

**Availability:** iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)

```swift
var optionsByRecordZoneID: [CKRecordZone.ID : CKFetchRecordZoneChangesOperation.ZoneOptions]? { get set }
```

## Discussion

You can associate each record zone ID with options that define what CloudKit fetches for that record zone.  See [`CKFetchRecordZoneChangesOperation.ZoneOptions`](zoneoptions.md) for more information.
