---
title: "AVMutableAudioMixInputParameters"
path: /documentation/avfoundation/avmutableaudiomixinputparameters
url: https://developer.apple.com/documentation/avfoundation/avmutableaudiomixinputparameters
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMutableAudioMixInputParameters

*Class*

The parameters you use when adding an audio track to a mix.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMutableAudioMixInputParameters
```

## Topics

### Creating input parameters

- [`init(track:)`](avmutableaudiomixinputparameters/init(track_)~e047c9.md) — Creates a mutable input parameters object for a given track.

### Managing the track ID

- [`trackID`](avmutableaudiomixinputparameters/trackid.md) — The identifier of the audio track to which the parameters should be applied.

### Setting the volume

- [`setVolume(_:at:)`](avmutableaudiomixinputparameters/setvolume(__at_)~531647.md) — Sets the value of the audio volume starting at the specified time.
- [`setVolumeRamp(fromStartVolume:toEndVolume:timeRange:)`](avmutableaudiomixinputparameters/setvolumeramp(fromstartvolume_toendvolume_timerange_)~fe81f4.md) — Sets a volume ramp to apply during a specified time range.

### Getting an audio tap

- [`audioTapProcessor`](avmutableaudiomixinputparameters/audiotapprocessor.md) — The audio processing tap associated with the track.

### Time pitch settings

- [`audioTimePitchAlgorithm`](avmutableaudiomixinputparameters/audiotimepitchalgorithm.md) — The processing algorithm used to manage audio pitch for scaled audio edits.
- [`AVAudioTimePitchAlgorithm`](avaudiotimepitchalgorithm.md) — An algorithm used to set the audio pitch as the rate changes.

## Relationships

### Inherits From

- [`AVAudioMixInputParameters`](avaudiomixinputparameters.md) — An object that represents the parameters that you apply when adding an audio track to a mix.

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
- [`AVAudioMixInputParameters`](avaudiomixinputparameters.md) — An object that represents the parameters that you apply when adding an audio track to a mix.
- [`AVAudioMixInputParametersTrackID`](avaudiomixinputparameterstrackid.md) — Special value for the trackID property of AVAudioMixInputParameters.
- [`AVMutableAudioMix`](avmutableaudiomix.md) — An object that manages the input parameters for mixing audio tracks.
