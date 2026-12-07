---
title: "intendedSpatialExperience"
path: /documentation/corehaptics/chhapticengine/intendedspatialexperience-55ca0
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/intendedspatialexperience-55ca0
kind: property
module: CoreHaptics
platforms: "visionOS 26.0+"
---

# intendedSpatialExperience

*Instance Property*

The CHHapticEngine’s intended [`SpatialAudioExperience`](../../audiotoolbox/spatialaudioexperience.md).

**Availability:** visionOS 26.0+

```swift
var intendedSpatialExperience: any SpatialAudioExperience { get set }
```

## Discussion

Only useful for engines that have audio output.

If unspecified, the property value defaults to [`AutomaticSpatialAudio`](../../audiotoolbox/automaticspatialaudio.md).
