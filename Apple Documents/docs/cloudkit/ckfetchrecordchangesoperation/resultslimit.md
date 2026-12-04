---
title: "resultsLimit"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/resultslimit
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/resultslimit
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# resultsLimit

*Instance Property*

The maximum number of changed records to report with this operation object.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
var resultsLimit: Int { get set }
```

## Discussion

Use this property to limit the number of results in situations where you expect the number of changed records to be large. The default value is 0, which causes the server to return an appropriate number of results using dynamic conditions.

When the number of returned results exceeds the results limit, the operation object sets the [`moreComing`](morecoming.md) property to [`true`](../../swift/true.md) before executing the block in the [`fetchRecordChangesCompletionBlock`](fetchrecordchangescompletionblock.md) property. In your block, check the value of that property, and if it’s [`true`](../../swift/true.md), create a new [`CKFetchRecordChangesOperation`](../ckfetchrecordchangesoperation.md) object to fetch more results.

## See Also

### Configuring the Fetch Record Changes Operation

- [`recordZoneID`](recordzoneid.md) — The ID of the record zone with the records you want to fetch. *(deprecated)*
- [`previousServerChangeToken`](previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes. *(deprecated)*
- [`desiredKeys`](desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`moreComing`](morecoming.md) — A Boolean value that indicates whether more results are available. *(deprecated)*
