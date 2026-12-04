---
title: "audioSettings"
path: /documentation/avfoundation/avoutputsettingsassistant/audiosettings
url: https://developer.apple.com/documentation/avfoundation/avoutputsettingsassistant/audiosettings
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# audioSettings

*Instance Property*

An audio settings dictionary.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var audioSettings: [String : Any]? { get }
```

## Discussion

The value of this property may change as a result of setting a new value for the [`sourceAudioFormat`](sourceaudioformat.md) property. See [Audio settings](../audio-settings.md) for keys and values.

## See Also

### Configuring output settings

- [`outputFileType`](outputfiletype.md) — A uniform type identifier (UTI) that indicates the type of file to write.
- [`sourceAudioFormat`](sourceaudioformat.md) — The format of the source audio data.
- [`videoSettings`](videosettings.md) — A video settings dictionary.
- [`sourceVideoFormat`](sourcevideoformat.md) — The format of the source video data.
- [`sourceVideoMinFrameDuration`](sourcevideominframeduration.md) — A time value that describes the minimum frame duration of the video data.
- [`sourceVideoAverageFrameDuration`](sourcevideoaverageframeduration.md) — A time value that describes the average frame duration of the video data.
