---
title: "connect(_:to:fromBus:toBus:format:)"
path: /documentation/avfaudio/avaudioengine/connect(_:to:frombus:tobus:format:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/connect(_:to:frombus:tobus:format:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# connect(_:to:fromBus:toBus:format:)

*Instance Method*

Establishes a connection between two nodes, specifying the input and output busses.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func connect(_ node1: AVAudioNode, to node2: AVAudioNode, fromBus bus1: AVAudioNodeBus, toBus bus2: AVAudioNodeBus, format: AVAudioFormat?)
```

## Parameters

- `node1`: The source audio node.
- `node2`: The destination audio node.
- `bus1`: The output bus of the source audio node.
- `bus2`: The input bus of the destination audio node.
- `format`: If not `NULL`, the engine uses this value for the format of the source audio node’s output bus. In all cases, the engine matches the format of the destination audio node’s input bus to the source audio node’s output bus.

## Discussion

Audio nodes have input and output busses ([`AVAudioNodeBus`](../avaudionodebus.md)). Use this method to establish connections between audio nodes. Connections are always one-to-one, never one-to-many or many-to-one.

> **Note**
>
>  This breaks any preexisting connections that involve the source’s output bus or the destination’s input bus.

## See Also

### Connecting and disconnecting audio nodes

- [`connectNode(_:to:format:)`](connectnode(__to_format_)~4b817c.md)
- [`connectNode(_:to:fromBus:toBus:format:)`](connectnode(__to_frombus_tobus_format_)~bf95bf.md)
- [`connectNode(_:to:fromBus:format:)`](connectnode(__to_frombus_format_)~00847d.md)
- [`connect(_:to:format:)`](connect(__to_format_)~03ef3c.md) — Establishes a connection between two nodes. *(deprecated)*
- [`disconnectNodeInput(_:)`](disconnectnodeinput(__)~4c0b9f.md) — Removes all input connections of the node.
- [`disconnectNodeInput(_:bus:)`](disconnectnodeinput(__bus_)~3487d9.md) — Removes the input connection of a node on the specified bus.
- [`disconnectNodeOutput(_:)`](disconnectnodeoutput(__)~246cd1.md) — Removes all output connections of a node.
- [`disconnectNodeOutput(_:bus:)`](disconnectnodeoutput(__bus_)~6110fb.md) — Removes the output connection of a node on the specified bus.
