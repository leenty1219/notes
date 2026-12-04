---
title: "AVAudioMix"
path: /documentation/avfoundation/avaudiomix
url: https://developer.apple.com/documentation/avfoundation/avaudiomix
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVAudioMix

*Class*

An object that manages the input parameters for mixing audio tracks.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVAudioMix
```

## Topics

### Retrieving input parameters

- [`inputParameters`](avaudiomix/inputparameters.md) — An array of input parameters for the mix.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableAudioMix`](avmutableaudiomix.md) — An object that manages the input parameters for mixing audio tracks.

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

- [`AVAudioMixInputParameters`](avaudiomixinputparameters.md) — An object that represents the parameters that you apply when adding an audio track to a mix.
- [`AVAudioMixInputParametersTrackID`](avaudiomixinputparameterstrackid.md) — Special value for the trackID property of AVAudioMixInputParameters.
- [`AVMutableAudioMix`](avmutableaudiomix.md) — An object that manages the input parameters for mixing audio tracks.
- [`AVMutableAudioMixInputParameters`](avmutableaudiomixinputparameters.md) — The parameters you use when adding an audio track to a mix.
