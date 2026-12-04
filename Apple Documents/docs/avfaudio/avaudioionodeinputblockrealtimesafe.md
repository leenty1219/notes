---
title: "AVAudioIONodeInputBlockRealtimeSafe"
path: /documentation/avfaudio/avaudioionodeinputblockrealtimesafe
url: https://developer.apple.com/documentation/avfaudio/avaudioionodeinputblockrealtimesafe
kind: typealias
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioIONodeInputBlockRealtimeSafe

*Type Alias*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```occ
typedef const struct AudioBufferList *(^)(unsigned int) __attribute__((nonblocking)) AVAudioIONodeInputBlockRealtimeSafe;
```

## Discussion

Identical to AVAudioIONodeInputBlock, with the addition of a realtime-safety guarantee. When the engine is configured to operate in `AVAudioEngineManualRenderingModeRealtime`, use of this block is preferred.

## See Also

### Engine and nodes

- [Using voice processing](using-voice-processing.md) — Add voice-processing capabilities to your app by using audio engine.
- [`AVAudioEngine`](avaudioengine.md) — An object that manages a graph of audio nodes, controls playback, and configures real-time rendering constraints.
- [`AVAudioInputNode`](avaudioinputnode.md) — An object that connects to the system’s audio input.
- [`AVAudioOutputNode`](avaudiooutputnode.md) — An object that connects to the system’s audio output.
- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.
- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.
