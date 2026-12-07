---
title: "intendedSpatialExperience"
path: /documentation/corehaptics/chhapticengine/intendedspatialexperience-4hwkx
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/intendedspatialexperience-4hwkx
kind: property
module: Core Haptics
platforms: "visionOS 26.0+"
---

# intendedSpatialExperience

*Instance Property*

**Availability:** visionOS 26.0+

```occ
@property (copy, nonnull) CASpatialAudioExperience * intendedSpatialExperience;
```

## Discussion

The CHHapticEngine’s intended `CASpatialAudioExperience`.

Only useful for engines that have audio output. If unspecified, the property value defaults to `CAAutomaticSpatialAudio`.
