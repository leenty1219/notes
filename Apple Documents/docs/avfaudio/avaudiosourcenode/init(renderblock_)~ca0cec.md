---
title: "init(renderBlock:)"
path: /documentation/avfaudio/avaudiosourcenode/init(renderblock:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosourcenode/init(renderblock:)
kind: init
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(renderBlock:)

*Initializer*

Creates an audio source node with a block that supplies audio data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(renderBlock block: @escaping AVAudioSourceNodeRenderBlock)
```

## Parameters

- `block`: The block to supply audio data to the output.

## Discussion

When connecting the audio source node to another node, the system uses the connection format to set the audio format for the output bus.

Depending on the audio engine’s operating mode, call the block on real-time or nonreal-time threads. When rendering to a device, avoid making blocking calls within the block.

The system sets the node’s output format using the audio format for the render block. When reconnecting the node with a different output format, the audio format for the block changes.

## See Also

### Creating an audio source node

- [`AVAudioSourceNodeRenderBlock`](../avaudiosourcenoderenderblock.md) — A block that supplies audio data to an audio source node.
- [`init(format:renderBlock:)`](init(format_renderblock_)~89a0cd.md) — Creates an audio source node with the audio format and a block that supplies audio data.
