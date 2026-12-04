---
title: "CKSyncEngineFetchedZoneDeletion"
path: /documentation/cloudkit/cksyncenginefetchedzonedeletion
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchedzonedeletion
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineFetchedZoneDeletion

*Class*

An object that describes the deletion of a record zone.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEngineFetchedZoneDeletion : NSObject
```

## Topics

### Understanding the deletion

- [`zoneID`](cksyncenginefetchedzonedeletion/zoneid.md) — The identifier of the deleted record zone.
- [`reason`](cksyncenginefetchedzonedeletion/reason.md) — The reason for the deletion.
- [`CKSyncEngineZoneDeletionReason`](cksyncenginezonedeletionreason.md) — Describes the reason for a record zone deletion.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Accessing changes

- [`deletions`](cksyncenginefetcheddatabasechangesevent/deletions.md) — The fetched record zone deletions.
- [`modifications`](cksyncenginefetcheddatabasechangesevent/modifications.md) — The fetched record zone modifications.
