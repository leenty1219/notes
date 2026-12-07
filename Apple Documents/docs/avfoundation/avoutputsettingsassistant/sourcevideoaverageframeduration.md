---
title: "sourceVideoAverageFrameDuration"
path: /documentation/avfoundation/avoutputsettingsassistant/sourcevideoaverageframeduration
url: https://developer.apple.com/documentation/avfoundation/avoutputsettingsassistant/sourcevideoaverageframeduration
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# sourceVideoAverageFrameDuration

*Instance Property*

A time value that describes the average frame duration of the video data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var sourceVideoAverageFrameDuration: CMTime { get set }
```

## Discussion

Setting this property enables the output settings assistant to generate more complete video settings. After setting a value, requery the [`videoSettings`](videosettings.md) property to get the latest values.

The default value is `1/30`, which means the output settings assistant assumes that your source video has a frame rate of 30fps.

## See Also

### Configuring output settings

- [`outputFileType`](outputfiletype.md) — A uniform type identifier (UTI) that indicates the type of file to write.
- [`audioSettings`](audiosettings.md) — An audio settings dictionary.
- [`sourceAudioFormat`](sourceaudioformat.md) — The format of the source audio data.
- [`videoSettings`](videosettings.md) — A video settings dictionary.
- [`sourceVideoFormat`](sourcevideoformat.md) — The format of the source video data.
- [`sourceVideoMinFrameDuration`](sourcevideominframeduration.md) — A time value that describes the minimum frame duration of the video data.
