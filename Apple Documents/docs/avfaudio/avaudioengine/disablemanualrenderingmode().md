---
title: "disableManualRenderingMode()"
path: /documentation/avfaudio/avaudioengine/disablemanualrenderingmode()
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/disablemanualrenderingmode()
kind: method
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# disableManualRenderingMode()

*Instance Method*

Sets the engine to render to or from an audio device.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func disableManualRenderingMode()
```

## See Also

### Rendering audio manually

- [`enableManualRenderingMode(_:format:maximumFrameCount:)`](enablemanualrenderingmode(__format_maximumframecount_)~b9631f.md) — Sets the engine to operate in manual rendering mode with the render format and maximum frame count you specify.
- [`AVAudioEngineManualRenderingMode`](../avaudioenginemanualrenderingmode.md) — The two modes for manual rendering.
- [`renderOffline(_:to:)`](renderoffline(__to_)~4eb48f.md) — Makes a render call to the engine operating in the offline manual rendering mode.
- [`AVAudioEngineManualRenderingStatus`](../avaudioenginemanualrenderingstatus.md) — Status codes that return from the render call to the engine operating in manual rendering mode.
- [`AVAudioEngineManualRenderingError`](../avaudioenginemanualrenderingerror.md) — Constants that describe error codes that the framework returns from manual rendering mode methods.
