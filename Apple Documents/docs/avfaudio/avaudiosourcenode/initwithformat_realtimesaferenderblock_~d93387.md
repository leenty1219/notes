---
title: "initWithFormat:realtimeSafeRenderBlock:"
path: /documentation/avfaudio/avaudiosourcenode/initwithformat:realtimesaferenderblock:
url: https://developer.apple.com/documentation/avfaudio/avaudiosourcenode/initwithformat:realtimesaferenderblock:
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# initWithFormat:realtimeSafeRenderBlock:

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```occ
- (instancetype) initWithFormat:(AVAudioFormat *) format realtimeSafeRenderBlock:(AVAudioSourceNodeRenderBlockRealtimeSafe) block;
```

## Discussion

Identical to initWithFormat:renderBlock:, but requires a realtime-safe block. When the the engine is configured for realtime use (rendering to a device, or using `AVAudioEngineManualRenderingModeRealtime`) this initializer is preferred.

## See Also

### Creating an audio source node

- [`AVAudioSourceNodeRenderBlock`](../avaudiosourcenoderenderblock.md) — A block that supplies audio data to an audio source node.
- [`init(renderBlock:)`](init(renderblock_)~ca0cec.md) — Creates an audio source node with a block that supplies audio data.
- [`init(format:renderBlock:)`](init(format_renderblock_)~89a0cd.md) — Creates an audio source node with the audio format and a block that supplies audio data.
- [`initWithRealtimeSafeRenderBlock:`](initwithrealtimesaferenderblock_~9e3c0c.md)
