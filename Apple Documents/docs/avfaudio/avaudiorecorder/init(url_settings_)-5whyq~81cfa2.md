---
title: "init(url:settings:)"
path: /documentation/avfaudio/avaudiorecorder/init(url:settings:)-5whyq
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/init(url:settings:)-5whyq
kind: init
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(url:settings:)

*Initializer*

Creates an audio recorder with settings.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
init(url: URL, settings: [String : Any]) throws
```

## Parameters

- `url`: The file system location to record to.
- `settings`: The audio settings to use for the recording.

## Return Value

A new audio recorder, or [`nil`](../../objectivec/nil-227m0.md) if an error occurred.

## Discussion

The system supports the following keys when defining the format settings:

| Key | Supported Values |
|---|---|
| [`AVFormatIDKey`](../avformatidkey.md) | [`kAudioFormatLinearPCM`](../../coreaudiotypes/kaudioformatlinearpcm.md) ![](https://developer.apple.com/images/com.apple.avfaudio/spacer.png) [`kAudioFormatMPEG4AAC`](../../coreaudiotypes/kaudioformatmpeg4aac.md) ![](https://developer.apple.com/images/com.apple.avfaudio/spacer.png) [`kAudioFormatAppleLossless`](../../coreaudiotypes/kaudioformatapplelossless.md) ![](https://developer.apple.com/images/com.apple.avfaudio/spacer.png) [`kAudioFormatAppleIMA4`](../../coreaudiotypes/kaudioformatappleima4.md) ![](https://developer.apple.com/images/com.apple.avfaudio/spacer.png) [`kAudioFormatiLBC`](../../coreaudiotypes/kaudioformatilbc.md) ![](https://developer.apple.com/images/com.apple.avfaudio/spacer.png) [`kAudioFormatULaw`](../../coreaudiotypes/kaudioformatulaw.md) |
| [`AVSampleRateKey`](../avsampleratekey.md) | 8 kHz to 192 kHz |
| [`AVNumberOfChannelsKey`](../avnumberofchannelskey.md) | 1 to 64 |

The system supports additional configuration options based on your selected audio format. See [Linear PCM format settings](../../avfoundation/linear-pcm-format-settings.md) for information about customizing Linear PCM formats and [Encoder settings](../../avfoundation/encoder-settings.md) for compressed formats.

## See Also

### Creating an audio recorder

- [`init(url:format:)`](init(url_format_)-7herw~ca0664.md) — Creates an audio recorder with an audio format.
