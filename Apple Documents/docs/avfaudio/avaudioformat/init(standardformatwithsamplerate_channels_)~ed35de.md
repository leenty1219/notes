---
title: "init(standardFormatWithSampleRate:channels:)"
path: /documentation/avfaudio/avaudioformat/init(standardformatwithsamplerate:channels:)
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/init(standardformatwithsamplerate:channels:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(standardFormatWithSampleRate:channels:)

*Initializer*

Creates an audio format instance with the specified sample rate and channel count.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(standardFormatWithSampleRate sampleRate: Double, channels: AVAudioChannelCount)
```

## Parameters

- `sampleRate`: The sampling rate, in hertz.
- `channels`: The channel count.

## Return Value

A new `AVAudioFormat` instance, or `nil` if the initialization fails.

## Discussion

The returned `AVAudioFormat` instance uses the [`AVAudioCommonFormat.pcmFormatFloat32`](../avaudiocommonformat/pcmformatfloat32.md) format.

## See Also

### Related Documentation

- [`sampleRate`](samplerate.md) — The audio format sampling rate, in hertz.
- [`channelLayout`](channellayout.md) — The underlying audio channel layout.

### Creating an audio format

- [`init(standardFormatWithSampleRate:channelLayout:)`](init(standardformatwithsamplerate_channellayout_)~6797e6.md) — Creates an audio format instance as a deinterleaved float with the specified sample rate and channel layout.
- [`init(commonFormat:sampleRate:channels:interleaved:)`](init(commonformat_samplerate_channels_interleaved_)~4fd591.md) — Creates an audio format instance.
- [`init(commonFormat:sampleRate:interleaved:channelLayout:)`](init(commonformat_samplerate_interleaved_channellayout_)~eeea8e.md) — Creates an audio format instance with the specified audio format, sample rate, interleaved state, and channel layout.
- [`init(settings:)`](init(settings_)~3dd27f.md) — Creates an audio format instance using the specified settings dictionary.
- [`init(streamDescription:)`](init(streamdescription_)~035f78.md) — Creates an audio format instance from a stream description.
- [`init(streamDescription:channelLayout:)`](init(streamdescription_channellayout_)~d98ee8.md) — Creates an audio format instance from a stream description and channel layout.
- [`init(formatDescription:)`](init(formatdescription_)~9afb29.md)
- [`init(cmAudioFormatDescription:)`](init(cmaudioformatdescription_)-8rdfj~ce00d5.md) — Creates an audio format instance from a Core Media audio format description. *(deprecated)*
