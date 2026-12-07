---
title: "init(previousServerChangeToken:)"
path: /documentation/cloudkit/ckfetchdatabasechangesoperation/init(previousserverchangetoken:)
url: https://developer.apple.com/documentation/cloudkit/ckfetchdatabasechangesoperation/init(previousserverchangetoken:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(previousServerChangeToken:)

*Initializer*

Creates an operation for fetching database changes.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(previousServerChangeToken: CKServerChangeToken?)
```

## Parameters

- `previousServerChangeToken`: The change token that CloudKit uses to determine which database changes to return.

## Discussion

After creating the operation, assign a handler to the [`fetchDatabaseChangesCompletionBlock`](fetchdatabasechangescompletionblock.md) property so that you can process the operation’s results.

If this is your first fetch, or if you want to refetch all zones, pass `nil` for the change token. If you provide a change token from a previous [`CKFetchDatabaseChangesOperation`](../ckfetchdatabasechangesoperation.md), CloudKit returns only the zones with changes since that token. The per-database [`CKServerChangeToken`](../ckserverchangetoken.md) isn’t the same as the per-record zone [`CKServerChangeToken`](../ckserverchangetoken.md) from [`CKFetchRecordZoneChangesOperation`](../ckfetchrecordzonechangesoperation.md).

## See Also

### Creating an Operation

- [`init()`](init().md) — Creates an empty fetch database changes operation.
