---
title: "fetchAllRecordZones(completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetchallrecordzones(completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetchallrecordzones(completionhandler:)
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# fetchAllRecordZones(completionHandler:)

*Instance Method*

Fetches all record zones from the current database.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func fetchAllRecordZones(completionHandler: @escaping @Sendable ([CKRecordZone]?, (any Error)?) -> Void)
```

## Parameters

- `completionHandler`: The closure to execute with the fetch results.

## Discussion

The completion handler takes the following parameters:

- An array of fetched record zones, or `nil` if there’s an error. When present, the array contains at least one record zone, the default zone.
- An error if a problem occurs, or `nil` if CloudKit successfully fetches all record zones.

## See Also

### Fetching Record Zones

- [`recordZones(for:)`](recordzones(for_)~e29288.md) — Fetches the specified record zones and returns them to an awaiting caller.
- [`fetch(withRecordZoneIDs:completionHandler:)`](fetch(withrecordzoneids_completionhandler_)~5d97bb.md) — Fetches the specified record zones and delivers them to a completion handler.
- [`fetch(withRecordZoneID:completionHandler:)`](fetch(withrecordzoneid_completionhandler_)~b821e8.md) — Fetches a specific record zone.
