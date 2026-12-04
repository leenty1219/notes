---
title: "CKSyncEngineFetchChangesOptions"
path: /documentation/cloudkit/cksyncenginefetchchangesoptions
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchchangesoptions
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineFetchChangesOptions

*Class*

A set of options to use with a fetch operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEngineFetchChangesOptions : NSObject
```

## Topics

### Managing attributes

- [`operationGroup`](cksyncenginefetchchangesoptions/operationgroup.md) — The operation group to use for the underlying CloudKit operations.

### Instance Properties

- [`prioritizedZoneIDs`](cksyncenginefetchchangesoptions/prioritizedzoneids.md) — A list of zones that are prioritized over others while fetching changes.
- [`scope`](cksyncenginefetchchangesoptions/scope.md) — The scope in which to fetch changes from the server.

### Instance Methods

- [`initWithScope:`](cksyncenginefetchchangesoptions/initwithscope_~f0933e.md) — Initializes a set of options with the specific scope.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.

## See Also

### Invoking manual sync operations

- [`fetchChangesWithCompletionHandler:`](cksyncengine-4b4w9/fetchchangeswithcompletionhandler_~014233.md) — Fetches pending remote changes from the server.
- [`fetchChangesWithOptions:completionHandler:`](cksyncengine-4b4w9/fetchchangeswithoptions_completionhandler_~1e616f.md) — Fetches pending remote changes from the server using the specified options.
- [`sendChangesWithCompletionHandler:`](cksyncengine-4b4w9/sendchangeswithcompletionhandler_~6977cd.md) — Sends pending local changes to the server.
- [`sendChangesWithOptions:completionHandler:`](cksyncengine-4b4w9/sendchangeswithoptions_completionhandler_~9bf3aa.md) — Sends pending local changes to the server using the specified options.
- [`CKSyncEngineSendChangesOptions`](cksyncenginesendchangesoptions.md) — A set of options to use with a send operation.
