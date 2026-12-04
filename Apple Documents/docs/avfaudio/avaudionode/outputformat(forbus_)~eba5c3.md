---
title: "outputFormat(forBus:)"
path: /documentation/avfaudio/avaudionode/outputformat(forbus:)
url: https://developer.apple.com/documentation/avfaudio/avaudionode/outputformat(forbus:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputFormat(forBus:)

*Instance Method*

Retrieves the output format for the bus you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func outputFormat(forBus bus: AVAudioNodeBus) -> AVAudioFormat
```

## Parameters

- `bus`: An audio node bus.

## Return Value

An [`AVAudioFormat`](../avaudioformat.md) instance that represents the output format of the bus.

## See Also

### Inspecting output buses

- [`name(forOutputBus:)`](name(foroutputbus_)~1e1e5d.md) — Retrieves the name of the output bus you specify.
- [`numberOfOutputs`](numberofoutputs.md) — The number of output busses for the node.
