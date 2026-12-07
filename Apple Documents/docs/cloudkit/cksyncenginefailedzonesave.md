---
title: "CKSyncEngineFailedZoneSave"
path: /documentation/cloudkit/cksyncenginefailedzonesave
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefailedzonesave
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineFailedZoneSave

*Class*

An object that describes an unsuccessful attempt to modify a single record zone.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEngineFailedZoneSave : NSObject
```

## Topics

### Accessing the record zone

- [`recordZone`](cksyncenginefailedzonesave/recordzone.md) — The record zone that CloudKit is unable to modify.

### Accessing the error

- [`error`](cksyncenginefailedzonesave/error.md) — An error that describes the reason for the unsuccessful attempt to modify the associated record zone.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Accessing failed changes

- [`failedZoneDeletes`](cksyncenginesentdatabasechangesevent/failedzonedeletes.md) — The unique identifiers of the record zones CloudKit is unable to delete, and the reasons why.
- [`failedZoneSaves`](cksyncenginesentdatabasechangesevent/failedzonesaves.md) — The record zones that CloudKit is unable to modify.
