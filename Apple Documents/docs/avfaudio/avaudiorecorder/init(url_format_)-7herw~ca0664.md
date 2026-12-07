---
title: "init(url:format:)"
path: /documentation/avfaudio/avaudiorecorder/init(url:format:)-7herw
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/init(url:format:)-7herw
kind: init
module: AVFAudio
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(url:format:)

*Initializer*

Creates an audio recorder with an audio format.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
init(url: URL, format: AVAudioFormat) throws
```

## Parameters

- `url`: The file system location to record to.
- `format`: The audio format to use for the recording.

## Return Value

A new audio recorder, or [`nil`](../../objectivec/nil-227m0.md) if an error occurred.

## See Also

### Creating an audio recorder

- [`init(url:settings:)`](init(url_settings_)-5whyq~81cfa2.md) — Creates an audio recorder with settings.
