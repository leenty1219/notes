---
title: "outputConnectionPoints(for:outputBus:)"
path: /documentation/avfaudio/avaudioengine/outputconnectionpoints(for:outputbus:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/outputconnectionpoints(for:outputbus:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputConnectionPoints(for:outputBus:)

*Instance Method*

Returns connection information about a node’s output bus.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func outputConnectionPoints(for node: AVAudioNode, outputBus bus: AVAudioNodeBus) -> [AVAudioConnectionPoint]
```

## Parameters

- `node`: The node with the output connections you’re querying.
- `bus`: The node’s output bus for connections you’re querying.

## Return Value

An array of `AVAudioConnectionPoint` objects with connection information on the node’s output bus.

## Discussion

Connections are always one-to-one or one-to-many. This method returns an empty array if there are no connections on the node’s specified output bus.

## See Also

### Using connection points

- [`AVAudioConnectionPoint`](../avaudioconnectionpoint.md) — A representation of either a source or destination connection point in the audio engine.
- [`connect(_:to:fromBus:format:)`](connect(__to_frombus_format_)~4108d5.md) — Establishes a connection between a source node and multiple destination nodes. *(deprecated)*
- [`inputConnectionPoint(for:inputBus:)`](inputconnectionpoint(for_inputbus_)~05bcb7.md) — Returns connection information about a node’s input bus.
