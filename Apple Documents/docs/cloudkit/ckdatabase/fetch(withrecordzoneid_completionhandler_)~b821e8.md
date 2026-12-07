---
title: "fetch(withRecordZoneID:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetch(withrecordzoneid:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetch(withrecordzoneid:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# fetch(withRecordZoneID:completionHandler:)

*Instance Method*

Fetches a specific record zone.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func fetch(withRecordZoneID zoneID: CKRecordZone.ID, completionHandler: @escaping @Sendable (CKRecordZone?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func fetch(withRecordZoneID zoneID: CKRecordZone.ID) async throws -> CKRecordZone
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `zoneID`: The identifier of the record zone to fetch.
- `completionHandler`: The closure to execute with the fetch results.

## Discussion

The completion handler takes the following parameters:

- The fetched record zone, or `nil` if there’s an error.
- An error if a problem occurs, or `nil` if CloudKit successfully fetches the specified record zone.

For information on a more convenient way to fetch specific record zones, see [`recordZones(for:)`](recordzones(for_)~e29288.md) in Swift or [`CKFetchRecordZonesOperation`](../ckfetchrecordzonesoperation.md) in Objective-C.

## See Also

### Fetching Record Zones

- [`recordZones(for:)`](recordzones(for_)~e29288.md) — Fetches the specified record zones and returns them to an awaiting caller.
- [`fetch(withRecordZoneIDs:completionHandler:)`](fetch(withrecordzoneids_completionhandler_)~5d97bb.md) — Fetches the specified record zones and delivers them to a completion handler.
- [`fetchAllRecordZones(completionHandler:)`](fetchallrecordzones(completionhandler_)~c3814c.md) — Fetches all record zones from the current database.
