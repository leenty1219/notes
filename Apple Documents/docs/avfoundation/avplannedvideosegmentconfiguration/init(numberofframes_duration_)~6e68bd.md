---
title: "init(numberOfFrames:duration:)"
path: /documentation/avfoundation/avplannedvideosegmentconfiguration/init(numberofframes:duration:)
url: https://developer.apple.com/documentation/avfoundation/avplannedvideosegmentconfiguration/init(numberofframes:duration:)
kind: init
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# init(numberOfFrames:duration:)

*Initializer*

Creates an instance of AVPlannedVideoSegmentConfiguration specifying the number of frames in and total duration of the segment.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
init(numberOfFrames frameCount: Int, duration: CMTime)
```

## Parameters

- `frameCount`: The number of frames in this planned video segment.
- `duration`: The duration of this planned video segment.

## Return Value

An instance of AVPlannedVideoSegmentConfiguration.

## Discussion

For best results, frameCount and duration should be greater or equal to the minimumFrameCount and minimumDuration of AVPlannedVideoSegmentBoundaryGuidelines respectively. This initializer throws NSInvalidArgumentException if frameCount is less than or equal to 0, or duration is not numeric, or duration is less than or equal to 0.
