---
title: "channelLayout"
path: /documentation/avfaudio/avaudioformat/channellayout
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/channellayout
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# channelLayout

*Instance Property*

The underlying audio channel layout.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var channelLayout: AVAudioChannelLayout? { get }
```

## Discussion

Only formats with more than two channels require channel layouts.

## See Also

### Getting audio format values

- [`sampleRate`](samplerate.md) — The audio format sampling rate, in hertz.
- [`channelCount`](channelcount.md) — The number of channels of audio data.
- [`formatDescription`](formatdescription.md) — The audio format description to use with Core Media APIs.
