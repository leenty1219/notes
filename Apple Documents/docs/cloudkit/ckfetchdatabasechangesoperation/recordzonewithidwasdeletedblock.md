---
title: "recordZoneWithIDWasDeletedBlock"
path: /documentation/cloudkit/ckfetchdatabasechangesoperation/recordzonewithidwasdeletedblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchdatabasechangesoperation/recordzonewithidwasdeletedblock
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# recordZoneWithIDWasDeletedBlock

*Instance Property*

The closure to execute when a record zone no longer exists.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var recordZoneWithIDWasDeletedBlock: ((CKRecordZone.ID) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameter:

- **`zoneID`**: The deleted record zone’s ID.

## See Also

### Processing the Operation’s Results

- [`recordZoneWithIDChangedBlock`](recordzonewithidchangedblock.md) — The closure to execute with a single record zone change.
- [`recordZoneWithIDWasDeletedDueToUserEncryptedDataResetBlock`](recordzonewithidwasdeletedduetouserencrypteddataresetblock.md) — The closure to execute when a user-invoked account reset deletes a record zone.
- [`recordZoneWithIDWasPurgedBlock`](recordzonewithidwaspurgedblock.md) — The closure to execute when CloudKit purges a record zone.
- [`changeTokenUpdatedBlock`](changetokenupdatedblock.md) — The closure to execute when the change token updates.
- [`fetchDatabaseChangesCompletionBlock`](fetchdatabasechangescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
