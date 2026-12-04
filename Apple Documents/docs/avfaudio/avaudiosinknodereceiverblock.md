---
title: "AVAudioSinkNodeReceiverBlock"
path: /documentation/avfaudio/avaudiosinknodereceiverblock
url: https://developer.apple.com/documentation/avfaudio/avaudiosinknodereceiverblock
kind: typealias
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVAudioSinkNodeReceiverBlock

*Type Alias*

A block that receives audio data from an audio sink node.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias AVAudioSinkNodeReceiverBlock = (UnsafePointer<AudioTimeStamp>, AVAudioFrameCount, UnsafePointer<AudioBufferList>) -> OSStatus
```

## Parameters

- `timestamp`: The time the input data renders.
- `frameCount`: The number of sample frames of input the engine provides.
- `inputData`: The input audio data.

## Return Value

An `OSStatus` result code. When an error occurs, consider the audio data invalid.

## See Also

### Creating an audio sink node

- [`init(receiverBlock:)`](avaudiosinknode/init(receiverblock_)~6b81b1.md) — Creates an audio sink node with a block that receives audio data.
