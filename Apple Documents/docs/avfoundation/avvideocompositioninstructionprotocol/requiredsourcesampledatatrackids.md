---
title: "requiredSourceSampleDataTrackIDs"
path: /documentation/avfoundation/avvideocompositioninstructionprotocol/requiredsourcesampledatatrackids
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstructionprotocol/requiredsourcesampledatatrackids
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# requiredSourceSampleDataTrackIDs

*Instance Property*

The identifiers of the sample data tracks the instruction requires to compose frames.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
optional var requiredSourceSampleDataTrackIDs: [NSNumber] { get }
```

## Discussion

An empty array indicates the instruction requires no sample data.

## See Also

### Getting track ID settings

- [`passthroughTrackID`](passthroughtrackid.md) — An identifier of a source track to pass through without compositing.
- [`requiredSourceTrackIDs`](requiredsourcetrackids.md) — The identifiers of the video tracks the instruction requires to compose frames.
