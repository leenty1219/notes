---
title: "audioProcessing"
path: /documentation/avfaudio/avaudiosession/category-swift.struct/audioprocessing
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/category-swift.struct/audioprocessing
kind: property
module: AVFAudio
platforms: "iOS 3.0+ (deprecated 10.0), iPadOS 3.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)"
---

# audioProcessing

*Type Property*

The category for using an audio hardware codec or signal processor while not playing or recording audio.

**Availability:** iOS 3.0+ (deprecated 10.0), iPadOS 3.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)

```swift
static let audioProcessing: AVAudioSession.Category
```

## Discussion

This category disables playback (audio output) and disables recording (audio input). Use this category, for example, when performing offline audio format conversion.

## See Also

### Getting standard categories

- [`ambient`](ambient.md) — The category for an app in which sound playback is nonprimary — that is, your app also works with the sound turned off.
- [`multiRoute`](multiroute.md) — The category for routing distinct streams of audio data to different output devices at the same time.
- [`playAndRecord`](playandrecord.md) — The category for recording (input) and playback (output) of audio, such as for a Voice over Internet Protocol (VoIP) app.
- [`playback`](playback.md) — The category for playing recorded music or other sounds that are central to the successful use of your app.
- [`record`](record.md) — The category for recording audio while also silencing playback audio.
- [`soloAmbient`](soloambient.md) — The default audio session category.
