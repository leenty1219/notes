---
title: "init(streamDescription:channelLayout:)"
path: /documentation/avfaudio/avaudioformat/init(streamdescription:channellayout:)
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/init(streamdescription:channellayout:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(streamDescription:channelLayout:)

*Initializer*

Creates an audio format instance from a stream description and channel layout.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(streamDescription asbd: UnsafePointer<AudioStreamBasicDescription>, channelLayout layout: AVAudioChannelLayout?)
```

## Parameters

- `asbd`: The audio stream description.
- `layout`: The channel layout.

## Return Value

A new `AVAudioFormat` instance, or `nil` if the initialization fails.

## Discussion

When `layout` is `nil`, and `asbd` specifies one or two channels, this method assumes mono or stereo layout, respectively.

If the [`AudioStreamBasicDescription`](../../coreaudiotypes/audiostreambasicdescription.md) specifies more than two channels and `layout` is `nil`, this method fails and returns `nil`.

## See Also

### Creating an audio format

- [`init(standardFormatWithSampleRate:channelLayout:)`](init(standardformatwithsamplerate_channellayout_)~6797e6.md) — Creates an audio format instance as a deinterleaved float with the specified sample rate and channel layout.
- [`init(standardFormatWithSampleRate:channels:)`](init(standardformatwithsamplerate_channels_)~ed35de.md) — Creates an audio format instance with the specified sample rate and channel count.
- [`init(commonFormat:sampleRate:channels:interleaved:)`](init(commonformat_samplerate_channels_interleaved_)~4fd591.md) — Creates an audio format instance.
- [`init(commonFormat:sampleRate:interleaved:channelLayout:)`](init(commonformat_samplerate_interleaved_channellayout_)~eeea8e.md) — Creates an audio format instance with the specified audio format, sample rate, interleaved state, and channel layout.
- [`init(settings:)`](init(settings_)~3dd27f.md) — Creates an audio format instance using the specified settings dictionary.
- [`init(streamDescription:)`](init(streamdescription_)~035f78.md) — Creates an audio format instance from a stream description.
- [`init(formatDescription:)`](init(formatdescription_)~9afb29.md)
- [`init(cmAudioFormatDescription:)`](init(cmaudioformatdescription_)-8rdfj~ce00d5.md) — Creates an audio format instance from a Core Media audio format description. *(deprecated)*
