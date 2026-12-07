---
title: "AVAudioEnvironmentReverbParameters"
path: /documentation/avfaudio/avaudioenvironmentreverbparameters
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentreverbparameters
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioEnvironmentReverbParameters

*Class*

A class that encapsulates the parameters that you use to control the reverb of the environment node class.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioEnvironmentReverbParameters
```

## Overview

Use reverberation to simulate the acoustic characteristics of an environment. The [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) class has a built-in reverb that describe the space that the listener is in.

The reverb has a single filter that sits at the end of the chain. You use this filter to shape the overall sound of the reverb. For instance, select one of the reverb presets to simulate the general space, and then use the filter to brighten or darken the overall sound.

You can’t create a standalone instance of [`AVAudioEnvironmentReverbParameters`](avaudioenvironmentreverbparameters.md). Only an instance vended by a source object is valid, such as an [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) instance.

## Topics

### Enabling and disabling reverb

- [`enable`](avaudioenvironmentreverbparameters/enable.md) — A Boolean value that indicates whether reverberation is in an enabled state.

### Getting and setting reverb values

- [`level`](avaudioenvironmentreverbparameters/level.md) — Controls the amount of reverb, in decibels.
- [`filterParameters`](avaudioenvironmentreverbparameters/filterparameters.md) — A filter that the system applies to the output.
- [`loadFactoryReverbPreset(_:)`](avaudioenvironmentreverbparameters/loadfactoryreverbpreset(__)~e229fa.md) — Loads one of the reverbs factory presets.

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
- [`AVAudioEnvironmentDistanceAttenuationParameters`](avaudioenvironmentdistanceattenuationparameters.md) — An object that specifies the amount of attenuation distance, the gradual loss in audio intensity, and other characteristics.
- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
