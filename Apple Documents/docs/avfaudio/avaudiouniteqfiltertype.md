---
title: "AVAudioUnitEQFilterType"
path: /documentation/avfaudio/avaudiouniteqfiltertype
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteqfiltertype
kind: enum
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioUnitEQFilterType

*Enumeration*

Filter types available to use with the filter type property.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVAudioUnitEQFilterType
```

## Topics

### Creating a filter type

- [`init(rawValue:)`](avaudiouniteqfiltertype/init(rawvalue_)~856649.md)

### Choosing a filter type

- [`AVAudioUnitEQFilterType.parametric`](avaudiouniteqfiltertype/parametric.md) — A type that represents a parametric filter that derives from a Butterworth analog prototype.
- [`AVAudioUnitEQFilterType.lowPass`](avaudiouniteqfiltertype/lowpass.md) — A type that represents a simple Butterworth second-order low-pass filter.
- [`AVAudioUnitEQFilterType.highPass`](avaudiouniteqfiltertype/highpass.md) — A type that represents a simple Butterworth second-order high-pass filter.
- [`AVAudioUnitEQFilterType.resonantLowPass`](avaudiouniteqfiltertype/resonantlowpass.md) — A type that represents a low-pass filter with resonance support using the bandwidth parameter.
- [`AVAudioUnitEQFilterType.resonantHighPass`](avaudiouniteqfiltertype/resonanthighpass.md) — A type that represents a high-pass filter with resonance support using the bandwidth parameter.
- [`AVAudioUnitEQFilterType.bandPass`](avaudiouniteqfiltertype/bandpass.md) — A type that represents a bandpass filter.
- [`AVAudioUnitEQFilterType.bandStop`](avaudiouniteqfiltertype/bandstop.md) — A type that represents a band-stop filter, also known as a notch filter.
- [`AVAudioUnitEQFilterType.lowShelf`](avaudiouniteqfiltertype/lowshelf.md) — A type that represents a low-shelf filter.
- [`AVAudioUnitEQFilterType.highShelf`](avaudiouniteqfiltertype/highshelf.md) — A type that represents a high-shelf filter.
- [`AVAudioUnitEQFilterType.resonantLowShelf`](avaudiouniteqfiltertype/resonantlowshelf.md) — A type that represents a low-shelf filter with resonance support using the bandwidth parameter.
- [`AVAudioUnitEQFilterType.resonantHighShelf`](avaudiouniteqfiltertype/resonanthighshelf.md) — A type that represents a high-shelf filter with resonance support using the bandwidth parameter.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring a filter band

- [`bandwidth`](avaudiouniteqfilterparameters/bandwidth.md) — The bandwidth of the equalizer filter, in octaves.
- [`bypass`](avaudiouniteqfilterparameters/bypass.md) — The bypass state of the equalizer filter band.
- [`filterType`](avaudiouniteqfilterparameters/filtertype.md) — The equalizer filter type.
- [`frequency`](avaudiouniteqfilterparameters/frequency.md) — The frequency of the equalizer filter, in hertz.
- [`gain`](avaudiouniteqfilterparameters/gain.md) — The gain of the equalizer filter, in decibels.
