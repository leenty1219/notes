---
title: "connectNode(_:to:format:)"
path: /documentation/avfaudio/avaudioengine/connectnode(_:to:format:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/connectnode(_:to:format:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# connectNode(_:to:format:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func connectNode(_ node1: AVAudioNode, to node2: AVAudioNode, format: AVAudioFormat?) throws
```

## Discussion

Establish a connection between two nodes

This calls connect:to:fromBus:toBus:format: using bus 0 on the source node, and bus 0 on the destination node, except in the case of a destination which is a mixer, in which case the destination is the mixer’s nextAvailableInputBus.

## See Also

### Connecting and disconnecting audio nodes

- [`connectNode(_:to:fromBus:toBus:format:)`](connectnode(__to_frombus_tobus_format_)~bf95bf.md)
- [`connectNode(_:to:fromBus:format:)`](connectnode(__to_frombus_format_)~00847d.md)
- [`connect(_:to:format:)`](connect(__to_format_)~03ef3c.md) — Establishes a connection between two nodes. *(deprecated)*
- [`connect(_:to:fromBus:toBus:format:)`](connect(__to_frombus_tobus_format_)~441001.md) — Establishes a connection between two nodes, specifying the input and output busses. *(deprecated)*
- [`disconnectNodeInput(_:)`](disconnectnodeinput(__)~4c0b9f.md) — Removes all input connections of the node.
- [`disconnectNodeInput(_:bus:)`](disconnectnodeinput(__bus_)~3487d9.md) — Removes the input connection of a node on the specified bus.
- [`disconnectNodeOutput(_:)`](disconnectnodeoutput(__)~246cd1.md) — Removes all output connections of a node.
- [`disconnectNodeOutput(_:bus:)`](disconnectnodeoutput(__bus_)~6110fb.md) — Removes the output connection of a node on the specified bus.
