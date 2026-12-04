---
title: "connectNode(_:to:fromBus:toBus:format:)"
path: /documentation/avfaudio/avaudioengine/connectnode(_:to:frombus:tobus:format:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/connectnode(_:to:frombus:tobus:format:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# connectNode(_:to:fromBus:toBus:format:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func connectNode(_ node1: AVAudioNode, to node2: AVAudioNode, fromBus bus1: AVAudioNodeBus, toBus bus2: AVAudioNodeBus, format: AVAudioFormat?) throws
```

## Parameters

- `node1`: The source node
- `node2`: The destination node
- `bus1`: The output bus on the source node
- `bus2`: The input bus on the destination node
- `format`: If non-nil, the format of the source node’s output bus is set to this format. In all cases, the format of the destination node’s input bus is set to match that of the source node’s output bus.

## Discussion

Establish a connection between two nodes.

Nodes have input and output buses (AVAudioNodeBus). Use this method to establish one-to-one connections betweeen nodes. Connections made using this method are always one-to-one, never one-to-many or many-to-one.

Note that any pre-existing connection(s) involving the source’s output bus or the destination’s input bus will be broken.

## See Also

### Connecting and disconnecting audio nodes

- [`connectNode(_:to:format:)`](connectnode(__to_format_)~4b817c.md)
- [`connectNode(_:to:fromBus:format:)`](connectnode(__to_frombus_format_)~00847d.md)
- [`connect(_:to:format:)`](connect(__to_format_)~03ef3c.md) — Establishes a connection between two nodes. *(deprecated)*
- [`connect(_:to:fromBus:toBus:format:)`](connect(__to_frombus_tobus_format_)~441001.md) — Establishes a connection between two nodes, specifying the input and output busses. *(deprecated)*
- [`disconnectNodeInput(_:)`](disconnectnodeinput(__)~4c0b9f.md) — Removes all input connections of the node.
- [`disconnectNodeInput(_:bus:)`](disconnectnodeinput(__bus_)~3487d9.md) — Removes the input connection of a node on the specified bus.
- [`disconnectNodeOutput(_:)`](disconnectnodeoutput(__)~246cd1.md) — Removes all output connections of a node.
- [`disconnectNodeOutput(_:bus:)`](disconnectnodeoutput(__bus_)~6110fb.md) — Removes the output connection of a node on the specified bus.
