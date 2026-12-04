---
title: "AVAudioMixInputParameters"
path: /documentation/avfoundation/avaudiomixinputparameters
url: https://developer.apple.com/documentation/avfoundation/avaudiomixinputparameters
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVAudioMixInputParameters

*Class*

An object that represents the parameters that you apply when adding an audio track to a mix.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVAudioMixInputParameters
```

## Overview

You use an instance `AVAudioMixInputParameters` to apply audio volume ramps for an input to an audio mix. Mix parameters are associated with audio tracks via the [`trackID`](avaudiomixinputparameters/trackid.md) property.

Audio volume is currently supported as a time-varying parameter. `AVAudioMixInputParameters` has a mutable subclass, [`AVMutableAudioMixInputParameters`](avmutableaudiomixinputparameters.md).

Before the first time at which a volume is set, a volume of 1.0 used; after the last time for which a volume has been set, the last volume is used. Within the time range of a volume ramp, the volume is interpolated between the start volume and end volume of the ramp. For example, setting the volume to 1.0 at time 0 and also setting a volume ramp from a volume of 0.5 to 0.2 with a timeRange of [4.0, 5.0] results in an audio volume parameters that hold the volume constant at 1.0 from 0.0 sec to 4.0 sec, then cause it to jump to 0.5 and descend to 0.2 from 4.0 sec to 9.0 sec, holding constant at 0.2 thereafter.

Given that this is an immutable variant of the object, you should not allocate and initialize a version of this class yourself. Other classes may return instances of this class.

## Topics

### Getting the track ID

- [`trackID`](avaudiomixinputparameters/trackid.md) — The identifier of the audio track to which the parameters should be applied.

### Getting volume ramps

- [`getVolumeRamp(for:startVolume:endVolume:timeRange:)`](avaudiomixinputparameters/getvolumeramp(for_startvolume_endvolume_timerange_)~e17852.md) — Retrieves the volume ramp that includes the specified time.

### Getting an audio tap

- [`audioTapProcessor`](avaudiomixinputparameters/audiotapprocessor.md) — The audio processing tap associated with the track.

### Getting the time pitch algorithm setting

- [`audioTimePitchAlgorithm`](avaudiomixinputparameters/audiotimepitchalgorithm.md) — The processing algorithm used to manage audio pitch for scaled audio edits.
- [`AVAudioTimePitchAlgorithm`](avaudiotimepitchalgorithm.md) — An algorithm used to set the audio pitch as the rate changes.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableAudioMixInputParameters`](avmutableaudiomixinputparameters.md) — The parameters you use when adding an audio track to a mix.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Mixing

- [`AVAudioMix`](avaudiomix.md) — An object that manages the input parameters for mixing audio tracks.
- [`AVAudioMixInputParametersTrackID`](avaudiomixinputparameterstrackid.md) — Special value for the trackID property of AVAudioMixInputParameters.
- [`AVMutableAudioMix`](avmutableaudiomix.md) — An object that manages the input parameters for mixing audio tracks.
- [`AVMutableAudioMixInputParameters`](avmutableaudiomixinputparameters.md) — The parameters you use when adding an audio track to a mix.
