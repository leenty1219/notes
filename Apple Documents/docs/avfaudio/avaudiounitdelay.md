---
title: "AVAudioUnitDelay"
path: /documentation/avfaudio/avaudiounitdelay
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdelay
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitDelay

*Class*

An object that implements a delay effect.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitDelay
```

## Overview

A delay unit delays the input signal by the specified time interval and then blends it with the input signal. You can also control the amount of high-frequency roll-off to simulate the effect of a tape delay.

## Topics

### Configuring the delay

- [`delayTime`](avaudiounitdelay/delaytime.md) — The time for the input signal to reach the output.
- [`feedback`](avaudiounitdelay/feedback.md) — The amount of the output signal that feeds back into the delay line.
- [`lowPassCutoff`](avaudiounitdelay/lowpasscutoff.md) — The cutoff frequency above which high frequency content rolls off, in hertz.
- [`wetDryMix`](avaudiounitdelay/wetdrymix.md) — The blend of the wet and dry signals.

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
- [`AVAudioUnitReverb`](avaudiounitreverb.md) — An object that implements a reverb effect.
- [`AVAudioUnitEffect`](avaudiouniteffect.md) — An object that processes audio in real time.
