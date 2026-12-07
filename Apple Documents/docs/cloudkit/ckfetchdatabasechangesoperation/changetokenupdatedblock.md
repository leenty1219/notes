---
title: "changeTokenUpdatedBlock"
path: /documentation/cloudkit/ckfetchdatabasechangesoperation/changetokenupdatedblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchdatabasechangesoperation/changetokenupdatedblock
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# changeTokenUpdatedBlock

*Instance Property*

The closure to execute when the change token updates.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var changeTokenUpdatedBlock: ((CKServerChangeToken) -> Void)? { get set }
```

## Discussion

The closure executes periodically, and provides a new change token so that you don’t need to refetch previously fetched record zone changes in a subsequent operation.

## See Also

### Processing the Operation’s Results

- [`recordZoneWithIDChangedBlock`](recordzonewithidchangedblock.md) — The closure to execute with a single record zone change.
- [`recordZoneWithIDWasDeletedBlock`](recordzonewithidwasdeletedblock.md) — The closure to execute when a record zone no longer exists.
- [`recordZoneWithIDWasDeletedDueToUserEncryptedDataResetBlock`](recordzonewithidwasdeletedduetouserencrypteddataresetblock.md) — The closure to execute when a user-invoked account reset deletes a record zone.
- [`recordZoneWithIDWasPurgedBlock`](recordzonewithidwaspurgedblock.md) — The closure to execute when CloudKit purges a record zone.
- [`fetchDatabaseChangesCompletionBlock`](fetchdatabasechangescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
