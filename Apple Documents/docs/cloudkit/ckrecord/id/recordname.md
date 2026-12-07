---
title: "recordName"
path: /documentation/cloudkit/ckrecord/id/recordname
url: https://developer.apple.com/documentation/cloudkit/ckrecord/id/recordname
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# recordName

*Instance Property*

The unique name of the record.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
var recordName: String { get }
```

## Discussion

For share records that manage a shared record zone, this property’s value is always [`CKRecordNameZoneWideShare`](../../ckrecordnamezonewideshare.md).
