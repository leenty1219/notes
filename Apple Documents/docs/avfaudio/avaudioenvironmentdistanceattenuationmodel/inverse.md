---
title: "AVAudioEnvironmentDistanceAttenuationModel.inverse"
path: /documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel/inverse
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel/inverse
kind: case
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioEnvironmentDistanceAttenuationModel.inverse

*Case*

An inverse model that describes the drop-off in gain as the source moves away from the listener.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
case inverse
```

## Discussion

The framework calculates this value as `distanceGain = referenceDistance / (referenceDistance + rolloffFactor * (distance – referenceDistance))`.

## See Also

### Choosing an attenuation model

- [`AVAudioEnvironmentDistanceAttenuationModel.exponential`](exponential.md) — An exponential model that describes the drop-off in gain as the source moves away from the listener.
- [`AVAudioEnvironmentDistanceAttenuationModel.linear`](linear.md) — A linear model that describes the drop-off in gain as the source moves away from the listener.
