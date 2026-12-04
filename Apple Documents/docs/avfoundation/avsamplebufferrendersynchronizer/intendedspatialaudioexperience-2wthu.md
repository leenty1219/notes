---
title: "intendedSpatialAudioExperience"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/intendedspatialaudioexperience-2wthu
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/intendedspatialaudioexperience-2wthu
kind: property
module: AVFoundation
platforms: "visionOS 26.0+"
---

# intendedSpatialAudioExperience

*Instance Property*

The intended spatial audio experience applied to all AVSampleBufferAudioRenderers within this synchronizer.

**Availability:** visionOS 26.0+

```occ
@property (nonatomic, copy) CASpatialAudioExperience * intendedSpatialAudioExperience;
```

## Discussion

The default value of CAAutomaticSpatialAudio means the renderers use their AVAudioSession’s intended spatial experience. If the anchoring strategy is impossible (e.g. it uses a destroyed UIScene’s identifier), the renderers follow a “front” anchoring strategy instead.
