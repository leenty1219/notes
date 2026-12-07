---
title: "previousServerChangeToken"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/previousserverchangetoken
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/previousserverchangetoken
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# previousServerChangeToken

*Instance Property*

The token that identifies the starting point for retrieving changes.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
@NSCopying var previousServerChangeToken: CKServerChangeToken? { get set }
```

## Discussion

Each fetch request returns a unique token in addition to any changes. The token passes as a parameter to your [`fetchRecordChangesCompletionBlock`](fetchrecordchangescompletionblock.md) handler. During a subsequent fetch request, providing the previous token causes the server to return only the changes that occur after the previous fetch request. Tokens are opaque data objects that you can write to disk safely and reuse later.

Typically, you set the value of this property when you initialize the operation object. If you intend to change the record zone, update the value of the property before executing the operation or submitting it to a queue.

## See Also

### Configuring the Fetch Record Changes Operation

- [`recordZoneID`](recordzoneid.md) — The ID of the record zone with the records you want to fetch. *(deprecated)*
- [`desiredKeys`](desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`resultsLimit`](resultslimit.md) — The maximum number of changed records to report with this operation object. *(deprecated)*
- [`moreComing`](morecoming.md) — A Boolean value that indicates whether more results are available. *(deprecated)*
