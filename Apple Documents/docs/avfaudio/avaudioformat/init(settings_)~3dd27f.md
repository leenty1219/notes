---
title: "init(settings:)"
path: /documentation/avfaudio/avaudioformat/init(settings:)
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/init(settings:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(settings:)

*Initializer*

Creates an audio format instance using the specified settings dictionary.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(settings: [String : Any])
```

## Parameters

- `settings`: The settings dictionary.

## Return Value

A new `AVAudioFormat` instance, or `nil` if the initialization fails.

## Discussion

Note that many settings dictionary elements aren’t relevant for the format, so this method ignores them. For information about supported dictionary values, see [Audio settings](../../avfoundation/audio-settings.md).

## See Also

### Creating an audio format

- [`init(standardFormatWithSampleRate:channelLayout:)`](init(standardformatwithsamplerate_channellayout_)~6797e6.md) — Creates an audio format instance as a deinterleaved float with the specified sample rate and channel layout.
- [`init(standardFormatWithSampleRate:channels:)`](init(standardformatwithsamplerate_channels_)~ed35de.md) — Creates an audio format instance with the specified sample rate and channel count.
- [`init(commonFormat:sampleRate:channels:interleaved:)`](init(commonformat_samplerate_channels_interleaved_)~4fd591.md) — Creates an audio format instance.
- [`init(commonFormat:sampleRate:interleaved:channelLayout:)`](init(commonformat_samplerate_interleaved_channellayout_)~eeea8e.md) — Creates an audio format instance with the specified audio format, sample rate, interleaved state, and channel layout.
- [`init(streamDescription:)`](init(streamdescription_)~035f78.md) — Creates an audio format instance from a stream description.
- [`init(streamDescription:channelLayout:)`](init(streamdescription_channellayout_)~d98ee8.md) — Creates an audio format instance from a stream description and channel layout.
- [`init(formatDescription:)`](init(formatdescription_)~9afb29.md)
- [`init(cmAudioFormatDescription:)`](init(cmaudioformatdescription_)-8rdfj~ce00d5.md) — Creates an audio format instance from a Core Media audio format description. *(deprecated)*
