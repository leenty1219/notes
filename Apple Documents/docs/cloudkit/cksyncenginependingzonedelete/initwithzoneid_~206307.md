---
title: "initWithZoneID:"
path: /documentation/cloudkit/cksyncenginependingzonedelete/initwithzoneid:
url: https://developer.apple.com/documentation/cloudkit/cksyncenginependingzonedelete/initwithzoneid:
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# initWithZoneID:

*Instance Method*

Creates a pending zone delete for the specified record zone identifier.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (instancetype) initWithZoneID:(CKRecordZoneID *) zoneID;
```

## Parameters

- `zoneID`: The unique identifier of the record zone to delete.

## Return Value

An initialized pending zone delete.
