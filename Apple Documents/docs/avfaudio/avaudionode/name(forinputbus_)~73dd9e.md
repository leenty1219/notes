---
title: "name(forInputBus:)"
path: /documentation/avfaudio/avaudionode/name(forinputbus:)
url: https://developer.apple.com/documentation/avfaudio/avaudionode/name(forinputbus:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# name(forInputBus:)

*Instance Method*

Gets the name of the input bus you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func name(forInputBus bus: AVAudioNodeBus) -> String?
```

## Parameters

- `bus`: The input bus from an audio node.

## Return Value

The name of the input bus.

## See Also

### Inspecting input buses

- [`AVAudioNodeBus`](../avaudionodebus.md) — The index of a bus on an audio node.
- [`inputFormat(forBus:)`](inputformat(forbus_)~ca9302.md) — Gets the input format for the bus you specify.
- [`numberOfInputs`](numberofinputs.md) — The number of input busses for the node.
