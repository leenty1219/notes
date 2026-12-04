---
title: "manualRenderingMaximumFrameCount"
path: /documentation/avfaudio/avaudioengine/manualrenderingmaximumframecount
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/manualrenderingmaximumframecount
kind: property
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# manualRenderingMaximumFrameCount

*Instance Property*

The maximum number of PCM sample frames the engine produces in any single render call in manual rendering mode.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var manualRenderingMaximumFrameCount: AVAudioFrameCount { get }
```

## Discussion

If you get this property when the engine isn’t in manual rendering mode, it returns zero.

## See Also

### Getting manual rendering properties

- [`AVAudioEngineManualRenderingBlock`](../avaudioenginemanualrenderingblock.md) — The type that represents a block that renders the engine when operating in manual rendering mode.
- [`manualRenderingBlock`](manualrenderingblock.md) — The block that renders the engine when operating in manual rendering mode.
- [`manualRenderingFormat`](manualrenderingformat.md) — The render format of the engine in manual rendering mode.
- [`manualRenderingMode`](manualrenderingmode.md) — The manual rendering mode configured on the engine.
- [`manualRenderingSampleTime`](manualrenderingsampletime.md) — An indication of where the engine is on its render timeline in manual rendering mode.
- [`isAutoShutdownEnabled`](isautoshutdownenabled.md) — A Boolean value that indicates whether autoshutdown is in an enabled state.
- [`isInManualRenderingMode`](isinmanualrenderingmode.md) — A Boolean value that indicates whether the engine is operating in manual rendering mode.
