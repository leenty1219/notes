---
title: "delete(withRecordZoneID:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/delete(withrecordzoneid:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/delete(withrecordzoneid:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# delete(withRecordZoneID:completionHandler:)

*Instance Method*

Deletes a specific record zone.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func delete(withRecordZoneID zoneID: CKRecordZone.ID, completionHandler: @escaping @Sendable (CKRecordZone.ID?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func delete(withRecordZoneID zoneID: CKRecordZone.ID) async throws -> CKRecordZone.ID
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `zoneID`: The identifier of the record zone to delete.
- `completionHandler`: The closure to execute after CloudKit deletes the record zone.

## Discussion

> **Warning**
>
> Deleting a record zone is a permanent action that deletes every record in that zone. You can’t restore a deleted record zone.

The completion handler takes the following parameters:

- The identifier of the deleted record zone, or `nil` if there’s an error.
- An error if a problem occurs, or `nil` if CloudKit successfully deletes the record zone.

For information on a more convenient way to delete record zones, see [`modifyRecordZones(saving:deleting:)`](modifyrecordzones(saving_deleting_)~60f2c6.md).

## See Also

### Modifying Record Zones

- [`modifyRecordZones(saving:deleting:)`](modifyrecordzones(saving_deleting_)~60f2c6.md) — Modifies the specified record zones and returns the results to an awaiting caller.
- [`modifyRecordZones(saving:deleting:completionHandler:)`](modifyrecordzones(saving_deleting_completionhandler_)~d830a7.md) — Modifies the specified record zones and delivers the results to a completion handler.
- [`save(_:completionHandler:)`](save(__completionhandler_)-32ffr~620f27.md) — Saves a specific record zone.
