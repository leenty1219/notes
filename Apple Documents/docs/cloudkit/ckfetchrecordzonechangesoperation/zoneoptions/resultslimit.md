---
title: "resultsLimit"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneoptions/resultslimit
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneoptions/resultslimit
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)"
---

# resultsLimit

*Instance Property*

The maximum number of records to fetch from the record zone.

**Availability:** iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)

```swift
var resultsLimit: Int { get set }
```

## Discussion

Use this property to limit the number of results in situations where you expect a large number of records. The default value is 0, which causes the server to return an appropriate number of records using dynamic conditions.

When the number of records that CloudKit returns exceeds this limit, the operation sets the `moreComing` property to [`true`](../../../swift/true.md) when executing the [`recordZoneFetchCompletionBlock`](../recordzonefetchcompletionblock.md) handler.

## See Also

### Zone Change Options

- [`desiredKeys`](desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`previousServerChangeToken`](previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes. *(deprecated)*
