---
title: "disconnectNodeInput(_:)"
path: /documentation/avfaudio/avaudioengine/disconnectnodeinput(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/disconnectnodeinput(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# disconnectNodeInput(_:)

*Instance Method*

Removes all input connections of the node.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func disconnectNodeInput(_ node: AVAudioNode)
```

## Parameters

- `node`: The audio node with the inputs you want to disconnect.

## Discussion

Connections break on each of the audio node’s input buses.

## See Also

### Connecting and disconnecting audio nodes

- [`connectNode(_:to:format:)`](connectnode(__to_format_)~4b817c.md)
- [`connectNode(_:to:fromBus:toBus:format:)`](connectnode(__to_frombus_tobus_format_)~bf95bf.md)
- [`connectNode(_:to:fromBus:format:)`](connectnode(__to_frombus_format_)~00847d.md)
- [`connect(_:to:format:)`](connect(__to_format_)~03ef3c.md) — Establishes a connection between two nodes. *(deprecated)*
- [`connect(_:to:fromBus:toBus:format:)`](connect(__to_frombus_tobus_format_)~441001.md) — Establishes a connection between two nodes, specifying the input and output busses. *(deprecated)*
- [`disconnectNodeInput(_:bus:)`](disconnectnodeinput(__bus_)~3487d9.md) — Removes the input connection of a node on the specified bus.
- [`disconnectNodeOutput(_:)`](disconnectnodeoutput(__)~246cd1.md) — Removes all output connections of a node.
- [`disconnectNodeOutput(_:bus:)`](disconnectnodeoutput(__bus_)~6110fb.md) — Removes the output connection of a node on the specified bus.
