---
title: "AVAudioUnitTimeEffect"
path: /documentation/avfaudio/avaudiounittimeeffect
url: https://developer.apple.com/documentation/avfaudio/avaudiounittimeeffect
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitTimeEffect

*Class*

An object that processes audio in nonreal time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitTimeEffect
```

## Overview

A time effect audio unit represents an [`AVAudioUnit`](avaudiounit.md) with a type `kAudioUnitType_FormatConverter` (`aufc)`. These effects don’t process audio in real time. The [`AVAudioUnitVarispeed`](avaudiounitvarispeed.md) class is an example of a time effect unit.

## Topics

### Creating a time effect

- [`init(audioComponentDescription:)`](avaudiounittimeeffect/init(audiocomponentdescription_)~577010.md) — Creates a time effect audio unit with the specified description.

### Bypassing the time effect

- [`bypass`](avaudiounittimeeffect/bypass.md) — The bypass state of the audio unit.

## Relationships

### Inherits From

- [`AVAudioUnit`](avaudiounit.md) — A subclass of the audio node class that, processes audio either in real time or nonreal time, depending on the type of the audio unit.

### Inherited By

- [`AVAudioUnitTimePitch`](avaudiounittimepitch.md) — An object that provides a good-quality playback rate and pitch shifting independently of each other.
- [`AVAudioUnitVarispeed`](avaudiounitvarispeed.md) — An object that allows control of the playback rate.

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

- [`AVAudioUnitTimePitch`](avaudiounittimepitch.md) — An object that provides a good-quality playback rate and pitch shifting independently of each other.
- [`AVAudioUnitVarispeed`](avaudiounitvarispeed.md) — An object that allows control of the playback rate.
