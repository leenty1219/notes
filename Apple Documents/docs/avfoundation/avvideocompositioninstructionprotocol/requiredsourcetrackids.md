---
title: "requiredSourceTrackIDs"
path: /documentation/avfoundation/avvideocompositioninstructionprotocol/requiredsourcetrackids
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstructionprotocol/requiredsourcetrackids
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# requiredSourceTrackIDs

*Instance Property*

The identifiers of the video tracks the instruction requires to compose frames.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var requiredSourceTrackIDs: [NSValue]? { get }
```

## Discussion

If the value of this property is `nil`, the instruction requires all source tracks for composition.

## See Also

### Getting track ID settings

- [`passthroughTrackID`](passthroughtrackid.md) — An identifier of a source track to pass through without compositing.
- [`requiredSourceSampleDataTrackIDs`](requiredsourcesampledatatrackids.md) — The identifiers of the sample data tracks the instruction requires to compose frames.
