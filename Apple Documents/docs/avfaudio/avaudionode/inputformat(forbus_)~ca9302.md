---
title: "inputFormat(forBus:)"
path: /documentation/avfaudio/avaudionode/inputformat(forbus:)
url: https://developer.apple.com/documentation/avfaudio/avaudionode/inputformat(forbus:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputFormat(forBus:)

*Instance Method*

Gets the input format for the bus you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func inputFormat(forBus bus: AVAudioNodeBus) -> AVAudioFormat
```

## Parameters

- `bus`: An audio node bus.

## Return Value

An [`AVAudioFormat`](../avaudioformat.md) instance that represents the input format of the bus.

## See Also

### Related Documentation

- [AVFoundation Programming Guide](https://developer.apple.com/library/archive/documentation/AudioVideo/Conceptual/AVFoundationPG/Articles/00_Introduction.html#//apple_ref/doc/uid/TP40010188)

### Inspecting input buses

- [`AVAudioNodeBus`](../avaudionodebus.md) — The index of a bus on an audio node.
- [`name(forInputBus:)`](name(forinputbus_)~73dd9e.md) — Gets the name of the input bus you specify.
- [`numberOfInputs`](numberofinputs.md) — The number of input busses for the node.
