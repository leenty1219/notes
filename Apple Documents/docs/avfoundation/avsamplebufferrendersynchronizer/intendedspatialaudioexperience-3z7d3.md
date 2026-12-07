---
title: "intendedSpatialAudioExperience"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/intendedspatialaudioexperience-3z7d3
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/intendedspatialaudioexperience-3z7d3
kind: property
module: AVFoundation
platforms: "visionOS 26.0+"
---

# intendedSpatialAudioExperience

*Instance Property*

The synchronizer’s intended Spatial Audio experience.

**Availability:** visionOS 26.0+

```swift
var intendedSpatialAudioExperience: any SpatialAudioExperience { get set }
```

## Discussion

The value applies to all [`AVSampleBufferAudioRenderer`](../avsamplebufferaudiorenderer.md) objects within this synchronizer.

If unspecified, the property value defaults to [`CAAutomaticSpatialAudio`](../../audiotoolbox/caautomaticspatialaudio.md).
