---
title: "init(receiverBlock:)"
path: /documentation/avfaudio/avaudiosinknode/init(receiverblock:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosinknode/init(receiverblock:)
kind: init
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(receiverBlock:)

*Initializer*

Creates an audio sink node with a block that receives audio data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(receiverBlock block: @escaping AVAudioSinkNodeReceiverBlock)
```

## Parameters

- `block`: The block that receives audio data from the input.

## Discussion

When connecting the audio sink node to another node, the system uses the connection format to set the audio format for the input bus.

The system calls the block on the real-time thread when receiving input data. Avoid making blocking calls within the block.

When receiving data, the system sets the audio format using the node’s input format.

## See Also

### Creating an audio sink node

- [`AVAudioSinkNodeReceiverBlock`](../avaudiosinknodereceiverblock.md) — A block that receives audio data from an audio sink node.
