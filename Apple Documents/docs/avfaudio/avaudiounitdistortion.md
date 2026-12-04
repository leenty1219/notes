---
title: "AVAudioUnitDistortion"
path: /documentation/avfaudio/avaudiounitdistortion
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdistortion
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitDistortion

*Class*

An object that implements a multistage distortion effect.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitDistortion
```

## Topics

### Configuring the distortion

- [`loadFactoryPreset(_:)`](avaudiounitdistortion/loadfactorypreset(__)~ce4db9.md) — Configures the audio distortion unit by loading a distortion preset.
- [`AVAudioUnitDistortionPreset`](avaudiounitdistortionpreset.md) — Constants that represent preset audio distortions.

### Adjusting gain and mix

- [`preGain`](avaudiounitdistortion/pregain.md) — The gain that the audio unit applies to the signal before distortion, in decibels.
- [`wetDryMix`](avaudiounitdistortion/wetdrymix.md) — The blend of the distorted and dry signals.

## Relationships

### Inherits From

- [`AVAudioUnitEffect`](avaudiouniteffect.md) — An object that processes audio in real time.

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

### Audio effects

- [`AVAudioUnitEQ`](avaudiouniteq.md) — An object that implements a multiband equalizer.
- [`AVAudioUnitDelay`](avaudiounitdelay.md) — An object that implements a delay effect.
- [`AVAudioUnitReverb`](avaudiounitreverb.md) — An object that implements a reverb effect.
- [`AVAudioUnitEffect`](avaudiouniteffect.md) — An object that processes audio in real time.
