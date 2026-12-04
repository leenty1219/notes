---
title: "AVAssetExportSessionResumptionState"
path: /documentation/avfoundation/avassetexportsessionresumptionstate
url: https://developer.apple.com/documentation/avfoundation/avassetexportsessionresumptionstate
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetExportSessionResumptionState

*Class*

The current resumption state of the export session.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```occ
@interface AVAssetExportSessionResumptionState : NSObject
```

## Overview

Configure a resumable export session with [`configureForResumableExportWithCompletionHandler:`](avassetexportsession/configureforresumableexportwithcompletionhandler_~e226c6.md).

## Topics

### Inspecting the resumption state

- [`resumptionConfigured`](avassetexportsessionresumptionstate/resumptionconfigured.md) — A Boolean value that indicates whether the export session is configured as resumable.
- [`resumingFromPreviousState`](avassetexportsessionresumptionstate/resumingfrompreviousstate.md) — A Boolean value that indicates whether or not a resuming export is continuing from a previous state.
- [`configurationFailureReason`](avassetexportsessionresumptionstate/configurationfailurereason.md) — The reason that the export session couldn’t be configured as resumable.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Configuring resumable export

- [`configureForResumableExportWithCompletionHandler:`](avassetexportsession/configureforresumableexportwithcompletionhandler_~e226c6.md) — Attempts to configure the export session into resumption mode.
- [`AVAssetExportSession.ResumptionFailureReason`](avassetexportsession/resumptionfailurereason.md) — The reason that configuring the export session for resumption failed.
