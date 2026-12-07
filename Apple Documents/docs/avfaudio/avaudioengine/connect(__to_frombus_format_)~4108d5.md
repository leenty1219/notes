---
title: "connect(_:to:fromBus:format:)"
path: /documentation/avfaudio/avaudioengine/connect(_:to:frombus:format:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/connect(_:to:frombus:format:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# connect(_:to:fromBus:format:)

*Instance Method*

Establishes a connection between a source node and multiple destination nodes.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func connect(_ sourceNode: AVAudioNode, to destNodes: [AVAudioConnectionPoint], fromBus sourceBus: AVAudioNodeBus, format: AVAudioFormat?)
```

## Parameters

- `sourceNode`: The source node.
- `destNodes`: An array of [`AVAudioConnectionPoint`](../avaudioconnectionpoint.md) objects that specify destination nodes and busses.
- `sourceBus`: The output bus on the source node.
- `format`: If not `NULL`, the framework uses this value for the format of the source audio node’s output bus. In all cases, the framework matches the format of the destination audio node’s input bus to the source audio node’s output bus.

## Discussion

Connections that use this method are either one-to-one or one-to-many.

## See Also

### Using connection points

- [`AVAudioConnectionPoint`](../avaudioconnectionpoint.md) — A representation of either a source or destination connection point in the audio engine.
- [`inputConnectionPoint(for:inputBus:)`](inputconnectionpoint(for_inputbus_)~05bcb7.md) — Returns connection information about a node’s input bus.
- [`outputConnectionPoints(for:outputBus:)`](outputconnectionpoints(for_outputbus_)~71d539.md) — Returns connection information about a node’s output bus.
