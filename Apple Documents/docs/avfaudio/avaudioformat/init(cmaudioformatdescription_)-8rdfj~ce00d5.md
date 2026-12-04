---
title: "init(cmAudioFormatDescription:)"
path: /documentation/avfaudio/avaudioformat/init(cmaudioformatdescription:)-8rdfj
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/init(cmaudioformatdescription:)-8rdfj
kind: init
module: AVFAudio
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# init(cmAudioFormatDescription:)

*Initializer*

Creates an audio format instance from a Core Media audio format description.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
init(cmAudioFormatDescription formatDescription: CMAudioFormatDescription)
```

## Parameters

- `formatDescription`: The Core Media audio format description.

## Return Value

A new `AVAudioFormat` instance, or `nil` if `formatDescription` isn’t valid.

## See Also

### Creating an audio format

- [`init(standardFormatWithSampleRate:channelLayout:)`](init(standardformatwithsamplerate_channellayout_)~6797e6.md) — Creates an audio format instance as a deinterleaved float with the specified sample rate and channel layout.
- [`init(standardFormatWithSampleRate:channels:)`](init(standardformatwithsamplerate_channels_)~ed35de.md) — Creates an audio format instance with the specified sample rate and channel count.
- [`init(commonFormat:sampleRate:channels:interleaved:)`](init(commonformat_samplerate_channels_interleaved_)~4fd591.md) — Creates an audio format instance.
- [`init(commonFormat:sampleRate:interleaved:channelLayout:)`](init(commonformat_samplerate_interleaved_channellayout_)~eeea8e.md) — Creates an audio format instance with the specified audio format, sample rate, interleaved state, and channel layout.
- [`init(settings:)`](init(settings_)~3dd27f.md) — Creates an audio format instance using the specified settings dictionary.
- [`init(streamDescription:)`](init(streamdescription_)~035f78.md) — Creates an audio format instance from a stream description.
- [`init(streamDescription:channelLayout:)`](init(streamdescription_channellayout_)~d98ee8.md) — Creates an audio format instance from a stream description and channel layout.
- [`init(formatDescription:)`](init(formatdescription_)~9afb29.md)
