---
title: "capabilities"
path: /documentation/cloudkit/ckrecordzone/capabilities-swift.property
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/capabilities-swift.property
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# capabilities

*Instance Property*

The capabilities that the zone supports.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
var capabilities: CKRecordZone.Capabilities { get }
```

## Discussion

The server determines the capabilities of the zone and sets the value of this property when you save the record zone. Always check this property before performing tasks that require a specific capability.

Default zones don’t support any special capabilities. Custom zones in a private database support the options that [`CKRecordZone.Capabilities`](capabilities-swift.struct.md) provides.

## See Also

### Getting the Zone Attributes

- [`zoneID`](zoneid.md) — The unique ID of the zone.
- [`CKRecordZone.Capabilities`](capabilities-swift.struct.md) — The capabilities that a record zone supports.
