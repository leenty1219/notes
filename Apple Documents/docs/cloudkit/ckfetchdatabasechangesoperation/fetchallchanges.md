---
title: "fetchAllChanges"
path: /documentation/cloudkit/ckfetchdatabasechangesoperation/fetchallchanges
url: https://developer.apple.com/documentation/cloudkit/ckfetchdatabasechangesoperation/fetchallchanges
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# fetchAllChanges

*Instance Property*

A Boolean value that indicates whether to send repeated requests to the server.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var fetchAllChanges: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), the operation sends repeat requests to the server until it fetches all changes. CloudKit executes the handler you set on the [`changeTokenUpdatedBlock`](changetokenupdatedblock.md) property with a change token after each request.

The default value is [`true`](../../swift/true.md).

## See Also

### Configuring the Operation

- [`previousServerChangeToken`](previousserverchangetoken.md) — The server change token.
- [`resultsLimit`](resultslimit.md) — The maximum number of results that the operation fetches.
