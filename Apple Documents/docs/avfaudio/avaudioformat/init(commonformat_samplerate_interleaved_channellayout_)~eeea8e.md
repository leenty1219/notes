---
title: "init(commonFormat:sampleRate:interleaved:channelLayout:)"
path: /documentation/avfaudio/avaudioformat/init(commonformat:samplerate:interleaved:channellayout:)
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/init(commonformat:samplerate:interleaved:channellayout:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(commonFormat:sampleRate:interleaved:channelLayout:)

*Initializer*

Creates an audio format instance with the specified audio format, sample rate, interleaved state, and channel layout.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(commonFormat format: AVAudioCommonFormat, sampleRate: Double, interleaved: Bool, channelLayout layout: AVAudioChannelLayout)
```

## Parameters

- `format`: The audio format.
- `sampleRate`: The sampling rate, in hertz.
- `interleaved`: The Boolean value that indicates whether `format` is in an interleaved state.
- `layout`: The channel layout, which must not be `nil`.

## Return Value

A new `AVAudioFormat` instance.

## Discussion

For information about possible `format` values, see [`AVAudioCommonFormat`](../avaudiocommonformat.md).

## See Also

### Related Documentation

- [`sampleRate`](samplerate.md) — The audio format sampling rate, in hertz.
- [`isInterleaved`](isinterleaved.md) — A Boolean value that indicates whether the samples mix into one stream.
- [`commonFormat`](commonformat.md) — The common format identifier instance.
- [`channelLayout`](channellayout.md) — The underlying audio channel layout.

### Creating an audio format

- [`init(standardFormatWithSampleRate:channelLayout:)`](init(standardformatwithsamplerate_channellayout_)~6797e6.md) — Creates an audio format instance as a deinterleaved float with the specified sample rate and channel layout.
- [`init(standardFormatWithSampleRate:channels:)`](init(standardformatwithsamplerate_channels_)~ed35de.md) — Creates an audio format instance with the specified sample rate and channel count.
- [`init(commonFormat:sampleRate:channels:interleaved:)`](init(commonformat_samplerate_channels_interleaved_)~4fd591.md) — Creates an audio format instance.
- [`init(settings:)`](init(settings_)~3dd27f.md) — Creates an audio format instance using the specified settings dictionary.
- [`init(streamDescription:)`](init(streamdescription_)~035f78.md) — Creates an audio format instance from a stream description.
- [`init(streamDescription:channelLayout:)`](init(streamdescription_channellayout_)~d98ee8.md) — Creates an audio format instance from a stream description and channel layout.
- [`init(formatDescription:)`](init(formatdescription_)~9afb29.md)
- [`init(cmAudioFormatDescription:)`](init(cmaudioformatdescription_)-8rdfj~ce00d5.md) — Creates an audio format instance from a Core Media audio format description. *(deprecated)*
