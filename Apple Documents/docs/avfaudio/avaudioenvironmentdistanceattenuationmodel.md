---
title: "AVAudioEnvironmentDistanceAttenuationModel"
path: /documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentdistanceattenuationmodel
kind: enum
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioEnvironmentDistanceAttenuationModel

*Enumeration*

Types of distance attenuation models.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVAudioEnvironmentDistanceAttenuationModel
```

## Overview

Distance attenuation is the natural attenuation of sound when traveling from the source to the listener. The different attenuation models describe the drop-off in gain as the source moves away from the listener.

## Topics

### Creating an attenuation model

- [`init(rawValue:)`](avaudioenvironmentdistanceattenuationmodel/init(rawvalue_)~856649.md)

### Choosing an attenuation model

- [`AVAudioEnvironmentDistanceAttenuationModel.exponential`](avaudioenvironmentdistanceattenuationmodel/exponential.md) — An exponential model that describes the drop-off in gain as the source moves away from the listener.
- [`AVAudioEnvironmentDistanceAttenuationModel.inverse`](avaudioenvironmentdistanceattenuationmodel/inverse.md) — An inverse model that describes the drop-off in gain as the source moves away from the listener.
- [`AVAudioEnvironmentDistanceAttenuationModel.linear`](avaudioenvironmentdistanceattenuationmodel/linear.md) — A linear model that describes the drop-off in gain as the source moves away from the listener.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Choosing an attenuation model

- [`distanceAttenuationModel`](avaudioenvironmentdistanceattenuationparameters/distanceattenuationmodel.md) — The distance attenuation model that describes the drop-off in gain as the source moves away from the listener.
