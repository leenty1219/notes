---
title: "AVAudioEnvironmentDistanceAttenuationModel.linear"
path: /documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel/linear
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel/linear
kind: case
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioEnvironmentDistanceAttenuationModel.linear

*Case*

A linear model that describes the drop-off in gain as the source moves away from the listener.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
case linear
```

## Discussion

The framework calculates this value as `distanceGain = (1 – rolloffFactor * (distance – referenceDistance) / (maximumDistance – referenceDistance))`.

## See Also

### Choosing an attenuation model

- [`AVAudioEnvironmentDistanceAttenuationModel.exponential`](exponential.md) — An exponential model that describes the drop-off in gain as the source moves away from the listener.
- [`AVAudioEnvironmentDistanceAttenuationModel.inverse`](inverse.md) — An inverse model that describes the drop-off in gain as the source moves away from the listener.
