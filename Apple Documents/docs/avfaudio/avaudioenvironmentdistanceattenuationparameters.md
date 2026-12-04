---
title: "AVAudioEnvironmentDistanceAttenuationParameters"
path: /documentation/avfaudio/avaudioenvironmentdistanceattenuationparameters
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentdistanceattenuationparameters
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioEnvironmentDistanceAttenuationParameters

*Class*

An object that specifies the amount of attenuation distance, the gradual loss in audio intensity, and other characteristics.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioEnvironmentDistanceAttenuationParameters
```

## Overview

> **Important**
>
>  A source object (for example, [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md)) provides an instance to this object. You can’t create standalone instances.

## Topics

### Choosing an attenuation model

- [`distanceAttenuationModel`](avaudioenvironmentdistanceattenuationparameters/distanceattenuationmodel.md) — The distance attenuation model that describes the drop-off in gain as the source moves away from the listener.
- [`AVAudioEnvironmentDistanceAttenuationModel`](avaudioenvironmentdistanceattenuationmodel.md) — Types of distance attenuation models.

### Configuring distance attenuation

- [`maximumDistance`](avaudioenvironmentdistanceattenuationparameters/maximumdistance.md) — The distance beyond which the node applies no further attenuation, in meters.
- [`referenceDistance`](avaudioenvironmentdistanceattenuationparameters/referencedistance.md) — The minimum distance at which the node applies attenuation, in meters.
- [`rolloffFactor`](avaudioenvironmentdistanceattenuationparameters/rollofffactor.md) — A factor that determines the attenuation curve.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Spatial audio

- [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) — An object that simulates a 3D audio environment.
- [`AVAudioEnvironmentReverbParameters`](avaudioenvironmentreverbparameters.md) — A class that encapsulates the parameters that you use to control the reverb of the environment node class.
- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
