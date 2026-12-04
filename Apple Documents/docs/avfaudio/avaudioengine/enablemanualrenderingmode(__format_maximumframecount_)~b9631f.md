---
title: "enableManualRenderingMode(_:format:maximumFrameCount:)"
path: /documentation/avfaudio/avaudioengine/enablemanualrenderingmode(_:format:maximumframecount:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/enablemanualrenderingmode(_:format:maximumframecount:)
kind: method
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# enableManualRenderingMode(_:format:maximumFrameCount:)

*Instance Method*

Sets the engine to operate in manual rendering mode with the render format and maximum frame count you specify.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func enableManualRenderingMode(_ mode: AVAudioEngineManualRenderingMode, format pcmFormat: AVAudioFormat, maximumFrameCount: AVAudioFrameCount) throws
```

## Parameters

- `mode`: The manual rendering mode to use.
- `pcmFormat`: The format of the output PCM audio data from the engine.
- `maximumFrameCount`: The maximum number of PCM sample frames the engine produces in a single render call.

## Discussion

Use this method to configure the engine to render in response to requests from the client. You must stop the engine before calling this method. The render format must be a PCM format and match the format of the rendering buffer.

The source nodes can supply the input data in manual rendering mode. For more information, see [`AVAudioPlayerNode`](../avaudioplayernode.md) and [`AVAudioInputNode`](../avaudioinputnode.md).

## See Also

### Rendering audio manually

- [`AVAudioEngineManualRenderingMode`](../avaudioenginemanualrenderingmode.md) — The two modes for manual rendering.
- [`disableManualRenderingMode()`](disablemanualrenderingmode().md) — Sets the engine to render to or from an audio device.
- [`renderOffline(_:to:)`](renderoffline(__to_)~4eb48f.md) — Makes a render call to the engine operating in the offline manual rendering mode.
- [`AVAudioEngineManualRenderingStatus`](../avaudioenginemanualrenderingstatus.md) — Status codes that return from the render call to the engine operating in manual rendering mode.
- [`AVAudioEngineManualRenderingError`](../avaudioenginemanualrenderingerror.md) — Constants that describe error codes that the framework returns from manual rendering mode methods.
