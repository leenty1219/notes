---
title: "zoneID"
path: /documentation/cloudkit/ckrecordzone/zoneid
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/zoneid
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# zoneID

*Instance Property*

The unique ID of the zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var zoneID: CKRecordZone.ID { get }
```

## Discussion

The zone ID contains the name of the zone and the name of the user who owns the zone. Use this property to access both of those values.

## See Also

### Getting the Zone Attributes

- [`capabilities`](capabilities-swift.property.md) — The capabilities that the zone supports.
- [`CKRecordZone.Capabilities`](capabilities-swift.struct.md) — The capabilities that a record zone supports.
