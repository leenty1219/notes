---
title: "bus"
path: /documentation/avfaudio/avaudioconnectionpoint/bus
url: https://developer.apple.com/documentation/avfaudio/avaudioconnectionpoint/bus
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bus

*Instance Property*

The bus on the node in the connection point.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bus: AVAudioNodeBus { get }
```

## See Also

### Getting connection point properties

- [`inputConnectionPoint(for:inputBus:)`](../avaudioengine/inputconnectionpoint(for_inputbus_)~05bcb7.md) — Returns connection information about a node’s input bus.
- [`outputConnectionPoints(for:outputBus:)`](../avaudioengine/outputconnectionpoints(for_outputbus_)~71d539.md) — Returns connection information about a node’s output bus.
- [`node`](node.md) — The node in the connection point.
