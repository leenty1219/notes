---
title: "segmentBoundaryGuidelinesForVideoCodecType:videoEncoderSpecification:"
path: /documentation/avfoundation/avassetwritingplanner/segmentboundaryguidelinesforvideocodectype:videoencoderspecification:
url: https://developer.apple.com/documentation/avfoundation/avassetwritingplanner/segmentboundaryguidelinesforvideocodectype:videoencoderspecification:
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# segmentBoundaryGuidelinesForVideoCodecType:videoEncoderSpecification:

*Type Method*

Returns segment boundary guidelines that help clients determine how to segment compression video tracks with best results.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```occ
+ (AVPlannedVideoSegmentBoundaryGuidelines) segmentBoundaryGuidelinesForVideoCodecType:(AVVideoCodecType) videoCodecType videoEncoderSpecification:(NSDictionary *) videoEncoderSpecification;
```

## Parameters

- `videoCodecType`: The output videoCodecType for the video track.
- `videoEncoderSpecification`: The video encoder specification includes options for choosing a specific video encoder. This is a dictionary containing kVTVideoEncoderSpecification_* keys specified in the VideoToolbox framework.

## Return Value

An AVPlannedVideoSegmentBoundaryGuidelines.

## Discussion

The videoEncoderSpecification parameter here is the same encoder specification the client uses to compress the video track.

## See Also

### Getting segment boundary guidance

- [`segmentBoundaryRecommendations(forVideoTrack:minimumSegmentDuration:minimumSegmentFrameCount:)`](segmentboundaryrecommendations(forvideotrack_minimumsegmentduration_minimumsegmentframecount_)~59a7a8.md) — Returns segment boundary recommendations for a given source video asset track.
