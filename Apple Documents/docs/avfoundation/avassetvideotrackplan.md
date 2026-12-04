---
title: "AVAssetVideoTrackPlan"
path: /documentation/avfoundation/avassetvideotrackplan
url: https://developer.apple.com/documentation/avfoundation/avassetvideotrackplan
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetVideoTrackPlan

*Class*

AVAssetVideoTrackPlan holds information about a track and how it should be segmented and executed in an incremental writing session.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
class AVAssetVideoTrackPlan
```

## Overview

Call AVAssetWritingPlanner’s “planTrack:withSegmentsGeneratedBy:” method to add an AVAssetTrackPlan to the planner’s plan to include it in the incremental writing session. Use this class instead of the base class AVAssetTrackPlan if you are setting up AVAssetWriter with video compression. This configuration hints to the planner that it must coordinate segment boundaries transitions between segments. This is abstracted from the client via using either the resumableAssetWriterInputWithMediaType or createResumableCompressionSessionWithAllocator helper functions within the AVPlannedVideoSegmentWritingRequest.

## Topics

### Creating a video track plan

- [`init(videoCodecType:encoderSpecification:mediaType:segmentConfigurations:assemblyTrackID:)`](avassetvideotrackplan/init(videocodectype_encoderspecification_mediatype_segmentconfigurations_assemblytrackid_)~65c0f8.md) — Creates an instance of AVAssetVideoTrackPlan.

### Inspecting the video track plan

- [`videoCodecType`](avassetvideotrackplan/videocodectype.md) — Video codec type of this track

## Relationships

### Inherits From

- [`AVAssetTrackPlan`](avassettrackplan.md) — AVAssetTrackPlan holds information about a track and how it should be segmented and executed in an incremental writing session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Planned export

- [`AVAssetWritingPlanner`](avassetwritingplanner.md) — AVAssetWritingPlanner orchestrates incremental writing of media files.
- [`AVAssetWritingPlannerProgress`](avassetwritingplannerprogress.md) — AVAssetWritingPlannerProgress tracks the progress of incremental writing for each track in an AVAssetWritingPlanner session.
- [`AVAssetTrackPlan`](avassettrackplan.md) — AVAssetTrackPlan holds information about a track and how it should be segmented and executed in an incremental writing session.
- [`AVPlannedSegmentConfiguration`](avplannedsegmentconfiguration.md) — AVPlannedSegmentConfiguration describes the requirements for a planned segment in an incremental writing session executed by the AVAssetWritingPlanner. Subclasses of this type that are used from Swift must fulfill the requirements of a S...
- [`AVPlannedVideoSegmentConfiguration`](avplannedvideosegmentconfiguration.md) — AVPlannedVideoSegmentConfiguration describes the requirements for a planned video segment in an incremental writing session executed by the AVAssetWritingPlanner.
- [`AVPlannedSegmentWritingRequest`](avplannedsegmentwritingrequest.md) — AVPlannedSegmentWritingRequest encompasses a request from the AVAssetWritingPlanner to the client code to write one incremental track segment.
- [`AVPlannedVideoSegmentWritingRequest`](avplannedvideosegmentwritingrequest.md) — AVPlannedVideoSegmentWritingRequest encompasses a request from the AVAssetWritingPlanner to the client code to write one incremental video track segment with compression.
