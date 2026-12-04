---
title: "initWithZone:"
path: /documentation/cloudkit/cksyncenginependingzonesave/initwithzone:
url: https://developer.apple.com/documentation/cloudkit/cksyncenginependingzonesave/initwithzone:
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# initWithZone:

*Instance Method*

Creates a pending zone save for the specified record zone.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (instancetype) initWithZone:(CKRecordZone *) zone;
```

## Parameters

- `zone`: The record zone to save.

## Return Value

An initialized pending zone save.
