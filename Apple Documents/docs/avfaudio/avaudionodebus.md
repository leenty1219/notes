---
title: "AVAudioNodeBus"
path: /documentation/avfaudio/avaudionodebus
url: https://developer.apple.com/documentation/avfaudio/avaudionodebus
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioNodeBus

*Type Alias*

The index of a bus on an audio node.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVAudioNodeBus = Int
```

## Discussion

An [`AVAudioNodeBus`](avaudionodebus.md) represents a bus as a zero-based index. [`AVAudioNode`](avaudionode.md) objects potentially have multiple input and output busses.

## See Also

### Inspecting input buses

- [`inputFormat(forBus:)`](avaudionode/inputformat(forbus_)~ca9302.md) — Gets the input format for the bus you specify.
- [`name(forInputBus:)`](avaudionode/name(forinputbus_)~73dd9e.md) — Gets the name of the input bus you specify.
- [`numberOfInputs`](avaudionode/numberofinputs.md) — The number of input busses for the node.
