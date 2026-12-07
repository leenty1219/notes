---
title: "save(_:)"
path: /documentation/cloudkit/ckdatabase/save(_:)-7btlo
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/save(_:)-7btlo
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# save(_:)

*Instance Method*

Saves a specific record zone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func save(_ zone: CKRecordZone) async throws -> CKRecordZone
```

## Parameters

- `zone`: The record zone to save.

## Return Value

The saved record zone (as it appears on the server).

## Discussion

This method throws an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account.

For information on a more convenient way to save record zones, see [`modifyRecordZones(saving:deleting:)`](modifyrecordzones(saving_deleting_)~60f2c6.md).
