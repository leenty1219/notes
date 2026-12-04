---
title: "AVAudioUnitEQFilterParameters"
path: /documentation/avfaudio/avaudiouniteqfilterparameters
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteqfilterparameters
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioUnitEQFilterParameters

*Class*

An object that encapsulates the parameters that the equalizer uses.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioUnitEQFilterParameters
```

## Overview

> **Note**
>
>  Don’t create an instance of the `AVAudioUnitEQFilterParameters` class directly. Use the array that returns from the [`bands`](avaudiouniteq/bands.md) property of [`AVAudioUnitEQ`](avaudiouniteq.md).

## Topics

### Configuring a filter band

- [`bandwidth`](avaudiouniteqfilterparameters/bandwidth.md) — The bandwidth of the equalizer filter, in octaves.
- [`bypass`](avaudiouniteqfilterparameters/bypass.md) — The bypass state of the equalizer filter band.
- [`filterType`](avaudiouniteqfilterparameters/filtertype.md) — The equalizer filter type.
- [`AVAudioUnitEQFilterType`](avaudiouniteqfiltertype.md) — Filter types available to use with the filter type property.
- [`frequency`](avaudiouniteqfilterparameters/frequency.md) — The frequency of the equalizer filter, in hertz.
- [`gain`](avaudiouniteqfilterparameters/gain.md) — The gain of the equalizer filter, in decibels.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

### Configuring equalizer bands

- [`bands`](avaudiouniteq/bands.md) — An array of equalizer filter parameters.
- [`globalGain`](avaudiouniteq/globalgain.md) — The overall gain adjustment that the audio unit applies to the signal, in decibels.
