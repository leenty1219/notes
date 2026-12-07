---
title: "AVAudioSession.StereoOrientation.portraitUpsideDown"
path: /documentation/avfaudio/avaudiosession/stereoorientation/portraitupsidedown
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/stereoorientation/portraitupsidedown
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.StereoOrientation.portraitUpsideDown

*Case*

Audio capture should be vertically oriented, with the USB-C or Lightning connector on the top.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
case portraitUpsideDown
```

## Discussion

![An image showing the stereo orientation for the front and back data source.](https://developer.apple.com/images/com.apple.avfaudio/media-3633698@2x.png)

## See Also

### Choosing a stereo orientation

- [`AVAudioSession.StereoOrientation.none`](none.md) — The audio session isn’t configured for stereo recording.
- [`AVAudioSession.StereoOrientation.portrait`](portrait.md) — Audio capture should be vertically oriented, with the USB-C or Lightning connector on the bottom.
- [`AVAudioSession.StereoOrientation.landscapeRight`](landscaperight.md) — Audio capture should be horizontally oriented, with the USB-C or Lightning connector on the right.
- [`AVAudioSession.StereoOrientation.landscapeLeft`](landscapeleft.md) — Audio capture should be horizontally oriented, with the USB-C or Lightning connector on the left.
