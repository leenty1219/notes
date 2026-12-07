---
title: "AVAudioUnitReverb"
path: /documentation/avfaudio/avaudiounitreverb
url: https://developer.apple.com/documentation/avfaudio/avaudiounitreverb
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitReverb

*Class*

An object that implements a reverb effect.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitReverb
```

## Overview

A reverb simulates the acoustic characteristics of a particular environment. Use the different presets to simulate a particular space and blend it in with the original signal using the [`wetDryMix`](avaudiounitreverb/wetdrymix.md) property.

## Topics

### Loading a reverb preset

- [`loadFactoryPreset(_:)`](avaudiounitreverb/loadfactorypreset(__)~ce4db9.md) — Configures the audio unit as a reverb preset.
- [`AVAudioUnitReverbPreset`](avaudiounitreverbpreset.md) — Constants that represent preset reverbs.

### Adjusting the wet-dry mix

- [`wetDryMix`](avaudiounitreverb/wetdrymix.md) — The blend of the wet and dry signals.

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
- [`AVAudioUnitDistortion`](avaudiounitdistortion.md) — An object that implements a multistage distortion effect.
- [`AVAudioUnitDelay`](avaudiounitdelay.md) — An object that implements a delay effect.
- [`AVAudioUnitEffect`](avaudiouniteffect.md) — An object that processes audio in real time.
