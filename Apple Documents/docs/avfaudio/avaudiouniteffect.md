---
title: "AVAudioUnitEffect"
path: /documentation/avfaudio/avaudiouniteffect
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteffect
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitEffect

*Class*

An object that processes audio in real time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitEffect
```

## Overview

This processing uses [`AudioUnit`](../audiotoolbox/audiounit.md) of type effect, music effect, panner, remote effect, or remote music effect. These effects run in real time and process some number of audio input samples to produce several audio output samples. A delay unit is an example of an effect unit.

## Topics

### Creating an audio effect

- [`init(audioComponentDescription:)`](avaudiouniteffect/init(audiocomponentdescription_)~577010.md) — Creates an audio unit effect object with the specified description.

### Getting the bypass state

- [`bypass`](avaudiouniteffect/bypass.md) — The bypass state of the audio unit.

## Relationships

### Inherits From

- [`AVAudioUnit`](avaudiounit.md) — A subclass of the audio node class that, processes audio either in real time or nonreal time, depending on the type of the audio unit.

### Inherited By

- [`AVAudioUnitDelay`](avaudiounitdelay.md) — An object that implements a delay effect.
- [`AVAudioUnitDistortion`](avaudiounitdistortion.md) — An object that implements a multistage distortion effect.
- [`AVAudioUnitEQ`](avaudiouniteq.md) — An object that implements a multiband equalizer.
- [`AVAudioUnitReverb`](avaudiounitreverb.md) — An object that implements a reverb effect.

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
- [`AVAudioUnitReverb`](avaudiounitreverb.md) — An object that implements a reverb effect.
