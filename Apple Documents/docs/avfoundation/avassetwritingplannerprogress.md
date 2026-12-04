---
title: "AVAssetWritingPlannerProgress"
path: /documentation/avfoundation/avassetwritingplannerprogress
url: https://developer.apple.com/documentation/avfoundation/avassetwritingplannerprogress
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetWritingPlannerProgress

*Class*

AVAssetWritingPlannerProgress tracks the progress of incremental writing for each track in an AVAssetWritingPlanner session.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
class AVAssetWritingPlannerProgress
```

## Overview

This class provides per-track progress information as a percentage of the total duration completed. Progress can be queried by assemblyTrackID.

## Topics

### Getting progress

- [`overallProgress`](avassetwritingplannerprogress/overallprogress.md) — The overall progress across all tracks.
- [`progress(forTrack:)`](avassetwritingplannerprogress/progress(fortrack_)~79220a.md) — Returns the progress for a specific track identified by its assemblyTrackID.
- [`progress(forTrack:)`](avassetwritingplannerprogress/progress(fortrack_)~79220a.md) — Returns the progress for a specific track identified by its assemblyTrackID.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Planned export

- [`AVAssetWritingPlanner`](avassetwritingplanner.md) — AVAssetWritingPlanner orchestrates incremental writing of media files.
- [`AVAssetTrackPlan`](avassettrackplan.md) — AVAssetTrackPlan holds information about a track and how it should be segmented and executed in an incremental writing session.
- [`AVAssetVideoTrackPlan`](avassetvideotrackplan.md) — AVAssetVideoTrackPlan holds information about a track and how it should be segmented and executed in an incremental writing session.
- [`AVPlannedSegmentConfiguration`](avplannedsegmentconfiguration.md) — AVPlannedSegmentConfiguration describes the requirements for a planned segment in an incremental writing session executed by the AVAssetWritingPlanner. Subclasses of this type that are used from Swift must fulfill the requirements of a S...
- [`AVPlannedVideoSegmentConfiguration`](avplannedvideosegmentconfiguration.md) — AVPlannedVideoSegmentConfiguration describes the requirements for a planned video segment in an incremental writing session executed by the AVAssetWritingPlanner.
- [`AVPlannedSegmentWritingRequest`](avplannedsegmentwritingrequest.md) — AVPlannedSegmentWritingRequest encompasses a request from the AVAssetWritingPlanner to the client code to write one incremental track segment.
- [`AVPlannedVideoSegmentWritingRequest`](avplannedvideosegmentwritingrequest.md) — AVPlannedVideoSegmentWritingRequest encompasses a request from the AVAssetWritingPlanner to the client code to write one incremental video track segment with compression.
