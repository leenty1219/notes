---
title: "AVPlannedVideoSegmentWritingRequest"
path: /documentation/avfoundation/avplannedvideosegmentwritingrequest
url: https://developer.apple.com/documentation/avfoundation/avplannedvideosegmentwritingrequest
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVPlannedVideoSegmentWritingRequest

*Class*

AVPlannedVideoSegmentWritingRequest encompasses a request from the AVAssetWritingPlanner to the client code to write one incremental video track segment with compression.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
class AVPlannedVideoSegmentWritingRequest
```

## Overview

The client should respond to this request by writing the specified time range of data to a movie file at the specified segmentFileOutputURL, with start PTS zero. The client’s writing work may be completed asynchronously. If it completes successfully, it must call the `-finish` method on the request object. If writing the segment fails, it must call the `-finishWithError:` method on the request object.

## Topics

### Inspecting the request

- [`frameCount`](avplannedvideosegmentwritingrequest/framecount.md) — The number of frames in this planned video segment. This is provided for convenience, and is the same value that was configured for the segment in AVPlannedVideoSegmentConfiguration.

### Creating resumable compression sessions

- [`createResumableCompressionSession(width:height:codecType:encoderSpecification:sourceImageBufferAttributes:outputHandler:)`](avplannedvideosegmentwritingrequest/createresumablecompressionsession(width_height_codectype_encoderspecification_sourceimagebufferattributes_outputhandler_~ecafc5.md) — Helper function to create a VTCompressionSession that restores the video encoder state persisted at the end of the previous segment.

### Creating resumable writer inputs

- [`makeResumableWriterInput(for:outputSettings:sourceFormatHint:)`](avplannedvideosegmentwritingrequest/makeresumablewriterinput(for_outputsettings_sourceformathint_)~50ea26.md) — Helper function that returns a minimally configured AVAssetWriterInput object for writing the current segment.

## Relationships

### Inherits From

- [`AVPlannedSegmentWritingRequest`](avplannedsegmentwritingrequest.md) — AVPlannedSegmentWritingRequest encompasses a request from the AVAssetWritingPlanner to the client code to write one incremental track segment.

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
- [`AVAssetVideoTrackPlan`](avassetvideotrackplan.md) — AVAssetVideoTrackPlan holds information about a track and how it should be segmented and executed in an incremental writing session.
- [`AVPlannedSegmentConfiguration`](avplannedsegmentconfiguration.md) — AVPlannedSegmentConfiguration describes the requirements for a planned segment in an incremental writing session executed by the AVAssetWritingPlanner. Subclasses of this type that are used from Swift must fulfill the requirements of a S...
- [`AVPlannedVideoSegmentConfiguration`](avplannedvideosegmentconfiguration.md) — AVPlannedVideoSegmentConfiguration describes the requirements for a planned video segment in an incremental writing session executed by the AVAssetWritingPlanner.
- [`AVPlannedSegmentWritingRequest`](avplannedsegmentwritingrequest.md) — AVPlannedSegmentWritingRequest encompasses a request from the AVAssetWritingPlanner to the client code to write one incremental track segment.
