---
title: "initWithZoneIDs:"
path: /documentation/cloudkit/cksyncenginesendchangesscope/initwithzoneids:
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesendchangesscope/initwithzoneids:
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# initWithZoneIDs:

*Instance Method*

Creates a scope that contains only the given zone IDs. If `zoneIDs` is `nil`, then this scope contains all zones.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (instancetype) initWithZoneIDs:(NSSet<CKRecordZoneID *> *) zoneIDs;
```
