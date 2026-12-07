---
title: "excludedZoneIDs"
path: /documentation/cloudkit/cksyncenginefetchchangesscope/excludedzoneids
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchchangesscope/excludedzoneids
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# excludedZoneIDs

*Instance Property*

A specific set of zone IDs to exclude from this scope.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (copy, readonly) NSSet<CKRecordZoneID *> * excludedZoneIDs;
```

## Discussion

If you know that you don’t want to fetch changes for a particular set of zones, you can set those zones here.
