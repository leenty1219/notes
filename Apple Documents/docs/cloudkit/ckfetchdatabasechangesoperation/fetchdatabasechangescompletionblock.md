---
title: "fetchDatabaseChangesCompletionBlock"
path: /documentation/cloudkit/ckfetchdatabasechangesoperation/fetchdatabasechangescompletionblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchdatabasechangesoperation/fetchdatabasechangescompletionblock
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 15.0), iPadOS 10.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.12+ (deprecated 12.0), tvOS 10.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)"
---

# fetchDatabaseChangesCompletionBlock

*Instance Property*

The closure to execute when the operation finishes.

**Availability:** iOS 10.0+ (deprecated 15.0), iPadOS 10.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.12+ (deprecated 12.0), tvOS 10.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)

```swift
var fetchDatabaseChangesCompletionBlock: ((CKServerChangeToken?, Bool, (any Error)?) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameters:

- The change token to store and use in subsequent instances of [`CKFetchDatabaseChangesOperation`](../ckfetchdatabasechangesoperation.md).
- A Boolean value that indicates whether this is the final database change. If [`fetchAllChanges`](fetchallchanges.md) is [`false`](../../swift/false.md), it’s the app’s responsibility to create additional instances of [`CKFetchDatabaseChangesOperation`](../ckfetchdatabasechangesoperation.md) to fetch further changes.
- An error object that contains information about a problem, or `nil` if CloudKit successfully retrieves the database changes.

> **Note**
>
> The change token and error parameters are mutually exclusive — that is, the closure provides one of them but not both.

Your app is responsible for saving the change token at the end of the operation and providing it to future uses of [`CKFetchDatabaseChangesOperation`](../ckfetchdatabasechangesoperation.md). If the server returns a [`CKError.Code.changeTokenExpired`](../ckerror/code/changetokenexpired.md) error, the [`previousServerChangeToken`](previousserverchangetoken.md) value is stale and your app needs to clear its local cache and refetch the database changes, starting with a `nil` change token.

## See Also

### Processing the Operation’s Results

- [`recordZoneWithIDChangedBlock`](recordzonewithidchangedblock.md) — The closure to execute with a single record zone change.
- [`recordZoneWithIDWasDeletedBlock`](recordzonewithidwasdeletedblock.md) — The closure to execute when a record zone no longer exists.
- [`recordZoneWithIDWasDeletedDueToUserEncryptedDataResetBlock`](recordzonewithidwasdeletedduetouserencrypteddataresetblock.md) — The closure to execute when a user-invoked account reset deletes a record zone.
- [`recordZoneWithIDWasPurgedBlock`](recordzonewithidwaspurgedblock.md) — The closure to execute when CloudKit purges a record zone.
- [`changeTokenUpdatedBlock`](changetokenupdatedblock.md) — The closure to execute when the change token updates.
