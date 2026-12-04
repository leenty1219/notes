---
title: "AVAudioUnitTimePitch"
path: /documentation/avfaudio/avaudiounittimepitch
url: https://developer.apple.com/documentation/avfaudio/avaudiounittimepitch
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitTimePitch

*Class*

An object that provides a good-quality playback rate and pitch shifting independently of each other.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitTimePitch
```

## Topics

### Adjusting pitch and rate

- [`overlap`](avaudiounittimepitch/overlap.md) — The amount of overlap between segments of the input audio signal.
- [`pitch`](avaudiounittimepitch/pitch.md) — The amount to use to pitch shift the input signal.
- [`rate`](avaudiounittimepitch/rate.md) — The playback rate of the input signal.

## Relationships

### Inherits From

- [`AVAudioUnitTimeEffect`](avaudiounittimeeffect.md) — An object that processes audio in nonreal time.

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

### Time effects

- [`AVAudioUnitVarispeed`](avaudiounitvarispeed.md) — An object that allows control of the playback rate.
- [`AVAudioUnitTimeEffect`](avaudiounittimeeffect.md) — An object that processes audio in nonreal time.
