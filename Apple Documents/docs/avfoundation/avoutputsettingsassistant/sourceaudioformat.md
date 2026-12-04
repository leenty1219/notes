---
title: "sourceAudioFormat"
path: /documentation/avfoundation/avoutputsettingsassistant/sourceaudioformat
url: https://developer.apple.com/documentation/avfoundation/avoutputsettingsassistant/sourceaudioformat
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# sourceAudioFormat

*Instance Property*

The format of the source audio data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var sourceAudioFormat: CMAudioFormatDescription? { get set }
```

## Discussion

The default value is `nil`, which means the assistant doesn’t know the audio format. Setting a value for this property helps the assistant generate more complete audio settings. After setting a value, requery the [`audioSettings`](audiosettings.md) property to get the latest values.

## See Also

### Configuring output settings

- [`outputFileType`](outputfiletype.md) — A uniform type identifier (UTI) that indicates the type of file to write.
- [`audioSettings`](audiosettings.md) — An audio settings dictionary.
- [`videoSettings`](videosettings.md) — A video settings dictionary.
- [`sourceVideoFormat`](sourcevideoformat.md) — The format of the source video data.
- [`sourceVideoMinFrameDuration`](sourcevideominframeduration.md) — A time value that describes the minimum frame duration of the video data.
- [`sourceVideoAverageFrameDuration`](sourcevideoaverageframeduration.md) — A time value that describes the average frame duration of the video data.
