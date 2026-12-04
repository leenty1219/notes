---
title: "sourceVideoFormat"
path: /documentation/avfoundation/avoutputsettingsassistant/sourcevideoformat
url: https://developer.apple.com/documentation/avfoundation/avoutputsettingsassistant/sourcevideoformat
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# sourceVideoFormat

*Instance Property*

The format of the source video data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var sourceVideoFormat: CMVideoFormatDescription? { get set }
```

## Discussion

The default value is `nil`, which means the assistant doesn’t know the video format. Setting a value for this property helps the assistant generate more complete video settings. After setting a value, requery the [`videoSettings`](videosettings.md) property to get the latest values.

## See Also

### Configuring output settings

- [`outputFileType`](outputfiletype.md) — A uniform type identifier (UTI) that indicates the type of file to write.
- [`audioSettings`](audiosettings.md) — An audio settings dictionary.
- [`sourceAudioFormat`](sourceaudioformat.md) — The format of the source audio data.
- [`videoSettings`](videosettings.md) — A video settings dictionary.
- [`sourceVideoMinFrameDuration`](sourcevideominframeduration.md) — A time value that describes the minimum frame duration of the video data.
- [`sourceVideoAverageFrameDuration`](sourcevideoaverageframeduration.md) — A time value that describes the average frame duration of the video data.
