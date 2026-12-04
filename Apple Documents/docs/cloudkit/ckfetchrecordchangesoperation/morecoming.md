---
title: "moreComing"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/morecoming
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/morecoming
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# moreComing

*Instance Property*

A Boolean value that indicates whether more results are available.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
var moreComing: Bool { get }
```

## Discussion

If the server is unable to deliver all of the changed results with this operation object, it sets this property to [`true`](../../swift/true.md) before executing the block in the [`fetchRecordChangesCompletionBlock`](fetchrecordchangescompletionblock.md) property. To fetch the remaining changes, create a new [`CKFetchRecordChangesOperation`](../ckfetchrecordchangesoperation.md) object using the change token that the server returns.

## See Also

### Configuring the Fetch Record Changes Operation

- [`recordZoneID`](recordzoneid.md) — The ID of the record zone with the records you want to fetch. *(deprecated)*
- [`previousServerChangeToken`](previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes. *(deprecated)*
- [`desiredKeys`](desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`resultsLimit`](resultslimit.md) — The maximum number of changed records to report with this operation object. *(deprecated)*
