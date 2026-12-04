---
title: "CKSyncEngineFetchChangesScope"
path: /documentation/cloudkit/cksyncenginefetchchangesscope
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchchangesscope
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineFetchChangesScope

*Class*

A scope in which the sync engine will fetch changes from the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEngineFetchChangesScope : NSObject
```

## Topics

### Instance Properties

- [`excludedZoneIDs`](cksyncenginefetchchangesscope/excludedzoneids.md) — A specific set of zone IDs to exclude from this scope.
- [`zoneIDs`](cksyncenginefetchchangesscope/zoneids.md) — A specific set of zone IDs to include in the scope.

### Instance Methods

- [`containsZoneID:`](cksyncenginefetchchangesscope/containszoneid_~2a4b21.md) — Returns true if the specified zone ID is included in this scope.
- [`initWithExcludedZoneIDs:`](cksyncenginefetchchangesscope/initwithexcludedzoneids_~3e630a.md) — Creates a scope that includes all zones except the specified excluded zones.
- [`initWithZoneIDs:`](cksyncenginefetchchangesscope/initwithzoneids_~564a5e.md) — Creates a scope that includes only the specified set of zones.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
