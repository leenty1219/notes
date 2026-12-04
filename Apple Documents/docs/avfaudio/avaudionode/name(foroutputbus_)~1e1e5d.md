---
title: "name(forOutputBus:)"
path: /documentation/avfaudio/avaudionode/name(foroutputbus:)
url: https://developer.apple.com/documentation/avfaudio/avaudionode/name(foroutputbus:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# name(forOutputBus:)

*Instance Method*

Retrieves the name of the output bus you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func name(forOutputBus bus: AVAudioNodeBus) -> String?
```

## Parameters

- `bus`: The output bus from an audio node.

## Return Value

The name of the output bus.

## See Also

### Inspecting output buses

- [`outputFormat(forBus:)`](outputformat(forbus_)~eba5c3.md) — Retrieves the output format for the bus you specify.
- [`numberOfOutputs`](numberofoutputs.md) — The number of output busses for the node.
