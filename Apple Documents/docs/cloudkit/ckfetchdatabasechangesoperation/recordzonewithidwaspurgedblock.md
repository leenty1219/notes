---
title: "recordZoneWithIDWasPurgedBlock"
path: /documentation/cloudkit/ckfetchdatabasechangesoperation/recordzonewithidwaspurgedblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchdatabasechangesoperation/recordzonewithidwaspurgedblock
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# recordZoneWithIDWasPurgedBlock

*Instance Property*

The closure to execute when CloudKit purges a record zone.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var recordZoneWithIDWasPurgedBlock: ((CKRecordZone.ID) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameter:

- **`zoneID`**: The purged record zone’s ID.

## See Also

### Processing the Operation’s Results

- [`recordZoneWithIDChangedBlock`](recordzonewithidchangedblock.md) — The closure to execute with a single record zone change.
- [`recordZoneWithIDWasDeletedBlock`](recordzonewithidwasdeletedblock.md) — The closure to execute when a record zone no longer exists.
- [`recordZoneWithIDWasDeletedDueToUserEncryptedDataResetBlock`](recordzonewithidwasdeletedduetouserencrypteddataresetblock.md) — The closure to execute when a user-invoked account reset deletes a record zone.
- [`changeTokenUpdatedBlock`](changetokenupdatedblock.md) — The closure to execute when the change token updates.
- [`fetchDatabaseChangesCompletionBlock`](fetchdatabasechangescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
