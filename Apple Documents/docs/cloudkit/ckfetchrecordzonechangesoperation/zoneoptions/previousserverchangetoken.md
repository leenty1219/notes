---
title: "previousServerChangeToken"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneoptions/previousserverchangetoken
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneoptions/previousserverchangetoken
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)"
---

# previousServerChangeToken

*Instance Property*

The token that identifies the starting point for retrieving changes.

**Availability:** iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)

```swift
@NSCopying var previousServerChangeToken: CKServerChangeToken? { get set }
```

## Discussion

Each fetch request returns a unique token in addition to any changes. CloudKit passes the token to your [`recordZoneFetchCompletionBlock`](../recordzonefetchcompletionblock.md) handler. During a subsequent fetch request, providing the previous token causes the server to return only the changes since the previous fetch request. Tokens are opaque values that you can write to disk safely and reuse later.

## See Also

### Zone Change Options

- [`desiredKeys`](desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`resultsLimit`](resultslimit.md) — The maximum number of records to fetch from the record zone. *(deprecated)*
