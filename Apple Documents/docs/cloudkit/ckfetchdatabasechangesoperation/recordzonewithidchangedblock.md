---
title: "recordZoneWithIDChangedBlock"
path: /documentation/cloudkit/ckfetchdatabasechangesoperation/recordzonewithidchangedblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchdatabasechangesoperation/recordzonewithidchangedblock
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# recordZoneWithIDChangedBlock

*Instance Property*

The closure to execute with a single record zone change.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var recordZoneWithIDChangedBlock: ((CKRecordZone.ID) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameter:

- **`zoneID`**: The ID of the  record zone that contains changes.

## See Also

### Processing the Operation’s Results

- [`recordZoneWithIDWasDeletedBlock`](recordzonewithidwasdeletedblock.md) — The closure to execute when a record zone no longer exists.
- [`recordZoneWithIDWasDeletedDueToUserEncryptedDataResetBlock`](recordzonewithidwasdeletedduetouserencrypteddataresetblock.md) — The closure to execute when a user-invoked account reset deletes a record zone.
- [`recordZoneWithIDWasPurgedBlock`](recordzonewithidwaspurgedblock.md) — The closure to execute when CloudKit purges a record zone.
- [`changeTokenUpdatedBlock`](changetokenupdatedblock.md) — The closure to execute when the change token updates.
- [`fetchDatabaseChangesCompletionBlock`](fetchdatabasechangescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
