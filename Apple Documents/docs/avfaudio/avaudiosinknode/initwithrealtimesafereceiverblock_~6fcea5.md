---
title: "initWithRealtimeSafeReceiverBlock:"
path: /documentation/avfaudio/avaudiosinknode/initwithrealtimesafereceiverblock:
url: https://developer.apple.com/documentation/avfaudio/avaudiosinknode/initwithrealtimesafereceiverblock:
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# initWithRealtimeSafeReceiverBlock:

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```occ
- (instancetype) initWithRealtimeSafeReceiverBlock:(AVAudioSinkNodeReceiverBlockRealtimeSafe) block;
```

## Discussion

Identical to initWithReceiverBlock:, but requires a realtime-safe block and is the preferred initializer.

## See Also

### Creating an audio sink node

- [`AVAudioSinkNodeReceiverBlock`](../avaudiosinknodereceiverblock.md) — A block that receives audio data from an audio sink node.
- [`init(receiverBlock:)`](init(receiverblock_)~6b81b1.md) — Creates an audio sink node with a block that receives audio data.
