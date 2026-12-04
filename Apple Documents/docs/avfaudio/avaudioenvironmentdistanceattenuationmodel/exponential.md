---
title: "AVAudioEnvironmentDistanceAttenuationModel.exponential"
path: /documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel/exponential
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel/exponential
kind: case
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioEnvironmentDistanceAttenuationModel.exponential

*Case*

An exponential model that describes the drop-off in gain as the source moves away from the listener.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
case exponential
```

## Discussion

The framework calculates this value as `distanceGain = (distance / referenceDistance) ^ (-rolloffFactor)`.

## See Also

### Choosing an attenuation model

- [`AVAudioEnvironmentDistanceAttenuationModel.inverse`](inverse.md) — An inverse model that describes the drop-off in gain as the source moves away from the listener.
- [`AVAudioEnvironmentDistanceAttenuationModel.linear`](linear.md) — A linear model that describes the drop-off in gain as the source moves away from the listener.
