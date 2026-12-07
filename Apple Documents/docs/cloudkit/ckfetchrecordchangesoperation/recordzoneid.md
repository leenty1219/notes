---
title: "recordZoneID"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/recordzoneid
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/recordzoneid
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# recordZoneID

*Instance Property*

The ID of the record zone with the records you want to fetch.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
@NSCopying var recordZoneID: CKRecordZone.ID? { get set }
```

## Discussion

Typically, you set the value of this property when you initialize the operation object. If you intend to change the record zone, update the value before executing the operation or submitting it to a queue.

## See Also

### Configuring the Fetch Record Changes Operation

- [`previousServerChangeToken`](previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes. *(deprecated)*
- [`desiredKeys`](desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`resultsLimit`](resultslimit.md) — The maximum number of changed records to report with this operation object. *(deprecated)*
- [`moreComing`](morecoming.md) — A Boolean value that indicates whether more results are available. *(deprecated)*
