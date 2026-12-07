---
title: "save(_:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/save(_:completionhandler:)-32ffr
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/save(_:completionhandler:)-32ffr
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# save(_:completionHandler:)

*Instance Method*

Saves a specific record zone.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func save(_ zone: CKRecordZone, completionHandler: @escaping @Sendable (CKRecordZone?, (any Error)?) -> Void)
```

## Parameters

- `zone`: The record zone to save.
- `completionHandler`: The closure to execute after CloudKit saves the record.

## Discussion

The completion handler takes the following parameters:

- The saved record zone (as it appears on the server), or `nil` if there’s an error.
- An error if a problem occurs, or `nil` if CloudKit successfully saves the record zone.

For information on a more convenient way to save record zones, see [`modifyRecordZones(saving:deleting:)`](modifyrecordzones(saving_deleting_)~60f2c6.md).

## See Also

### Modifying Record Zones

- [`modifyRecordZones(saving:deleting:)`](modifyrecordzones(saving_deleting_)~60f2c6.md) — Modifies the specified record zones and returns the results to an awaiting caller.
- [`modifyRecordZones(saving:deleting:completionHandler:)`](modifyrecordzones(saving_deleting_completionhandler_)~d830a7.md) — Modifies the specified record zones and delivers the results to a completion handler.
- [`delete(withRecordZoneID:completionHandler:)`](delete(withrecordzoneid_completionhandler_)~4a7b05.md) — Deletes a specific record zone.
