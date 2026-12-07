---
title: "init(recordName:)"
path: /documentation/cloudkit/ckrecord/id/init(recordname:)
url: https://developer.apple.com/documentation/cloudkit/ckrecord/id/init(recordname:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(recordName:)

*Initializer*

Creates a new record ID with the specified name in the default zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(recordName: String)
```

## Parameters

- `recordName`: The name that identifies the record. The string must contain only ASCII characters, must not exceed 255 characters, and must not start with an underscore. If you specify an empty string for this parameter, the method throws an exception.

## Return Value

An initialized record ID object.

## Discussion

Use this method when you’re creating or searching for records in the default zone.

## See Also

### Creating a Record ID

- [`init(recordName:zoneID:)`](init(recordname_zoneid_)~fab7f2.md) — Creates a new record ID with the specified name and zone information.
- [`CKRecordNameZoneWideShare`](../../ckrecordnamezonewideshare.md) — The name of a share record that manages a shared record zone.
