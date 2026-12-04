---
title: "AVAudioUnitEQ"
path: /documentation/avfaudio/avaudiouniteq
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteq
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitEQ

*Class*

An object that implements a multiband equalizer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitEQ
```

## Overview

The [`AVAudioUnitEQFilterParameters`](avaudiouniteqfilterparameters.md) class encapsulates the filter parameters that the [`bands`](avaudiouniteq/bands.md) property array returns.

## Topics

### Creating an equalizer

- [`init(numberOfBands:)`](avaudiouniteq/init(numberofbands_)~e7f50c.md) — Creates an audio unit equalizer object with the specified number of bands.

### Configuring equalizer bands

- [`AVAudioUnitEQFilterParameters`](avaudiouniteqfilterparameters.md) — An object that encapsulates the parameters that the equalizer uses.
- [`bands`](avaudiouniteq/bands.md) — An array of equalizer filter parameters.
- [`globalGain`](avaudiouniteq/globalgain.md) — The overall gain adjustment that the audio unit applies to the signal, in decibels.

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

- [`AVAudioUnitDistortion`](avaudiounitdistortion.md) — An object that implements a multistage distortion effect.
- [`AVAudioUnitDelay`](avaudiounitdelay.md) — An object that implements a delay effect.
- [`AVAudioUnitReverb`](avaudiounitreverb.md) — An object that implements a reverb effect.
- [`AVAudioUnitEffect`](avaudiouniteffect.md) — An object that processes audio in real time.
