---
title: "renderOffline(_:to:)"
path: /documentation/avfaudio/avaudioengine/renderoffline(_:to:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/renderoffline(_:to:)
kind: method
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# renderOffline(_:to:)

*Instance Method*

Makes a render call to the engine operating in the offline manual rendering mode.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func renderOffline(_ numberOfFrames: AVAudioFrameCount, to buffer: AVAudioPCMBuffer) throws -> AVAudioEngineManualRenderingStatus
```

## Parameters

- `numberOfFrames`: The number of PCM sample frames to render.
- `buffer`: The PCM buffer the engine must render the audio for.

## Return Value

One of the status codes from [`AVAudioEngineManualRenderingStatus`](../avaudioenginemanualrenderingstatus.md). Irrespective of the returned status code, on exit, the output buffer’s [`frameLength`](../avaudiopcmbuffer/framelength.md) indicates the number of PCM samples the engine renders.

## See Also

### Rendering audio manually

- [`enableManualRenderingMode(_:format:maximumFrameCount:)`](enablemanualrenderingmode(__format_maximumframecount_)~b9631f.md) — Sets the engine to operate in manual rendering mode with the render format and maximum frame count you specify.
- [`AVAudioEngineManualRenderingMode`](../avaudioenginemanualrenderingmode.md) — The two modes for manual rendering.
- [`disableManualRenderingMode()`](disablemanualrenderingmode().md) — Sets the engine to render to or from an audio device.
- [`AVAudioEngineManualRenderingStatus`](../avaudioenginemanualrenderingstatus.md) — Status codes that return from the render call to the engine operating in manual rendering mode.
- [`AVAudioEngineManualRenderingError`](../avaudioenginemanualrenderingerror.md) — Constants that describe error codes that the framework returns from manual rendering mode methods.
