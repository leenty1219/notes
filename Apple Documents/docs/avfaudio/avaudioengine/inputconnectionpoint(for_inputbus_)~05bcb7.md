---
title: "inputConnectionPoint(for:inputBus:)"
path: /documentation/avfaudio/avaudioengine/inputconnectionpoint(for:inputbus:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/inputconnectionpoint(for:inputbus:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputConnectionPoint(for:inputBus:)

*Instance Method*

Returns connection information about a node’s input bus.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func inputConnectionPoint(for node: AVAudioNode, inputBus bus: AVAudioNodeBus) -> AVAudioConnectionPoint?
```

## Parameters

- `node`: The node with the input connection you’re querying.
- `bus`: The node’s input bus for the connection you’re querying.

## Return Value

An `AVAudioConnectionPoint` object with connection information on the node’s input bus.

## Discussion

Connections are always one-to-one or one-to-many. This method returns `nil` if there’s no connection on the node’s specified input bus.

## See Also

### Using connection points

- [`AVAudioConnectionPoint`](../avaudioconnectionpoint.md) — A representation of either a source or destination connection point in the audio engine.
- [`connect(_:to:fromBus:format:)`](connect(__to_frombus_format_)~4108d5.md) — Establishes a connection between a source node and multiple destination nodes. *(deprecated)*
- [`outputConnectionPoints(for:outputBus:)`](outputconnectionpoints(for_outputbus_)~71d539.md) — Returns connection information about a node’s output bus.
