---
title: "AVAudioConnectionPoint"
path: /documentation/avfaudio/avaudioconnectionpoint
url: https://developer.apple.com/documentation/avfaudio/avaudioconnectionpoint
kind: class
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioConnectionPoint

*Class*

A representation of either a source or destination connection point in the audio engine.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioConnectionPoint
```

## Overview

Instances of this class are immutable.

## Topics

### Creating a connection point

- [`init(node:bus:)`](avaudioconnectionpoint/init(node_bus_)~b17b82.md) — Creates a connection point object.

### Getting connection point properties

- [`inputConnectionPoint(for:inputBus:)`](avaudioengine/inputconnectionpoint(for_inputbus_)~05bcb7.md) — Returns connection information about a node’s input bus.
- [`outputConnectionPoints(for:outputBus:)`](avaudioengine/outputconnectionpoints(for_outputbus_)~71d539.md) — Returns connection information about a node’s output bus.
- [`bus`](avaudioconnectionpoint/bus.md) — The bus on the node in the connection point.
- [`node`](avaudioconnectionpoint/node.md) — The node in the connection point.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using connection points

- [`connect(_:to:fromBus:format:)`](avaudioengine/connect(__to_frombus_format_)~4108d5.md) — Establishes a connection between a source node and multiple destination nodes. *(deprecated)*
- [`inputConnectionPoint(for:inputBus:)`](avaudioengine/inputconnectionpoint(for_inputbus_)~05bcb7.md) — Returns connection information about a node’s input bus.
- [`outputConnectionPoints(for:outputBus:)`](avaudioengine/outputconnectionpoints(for_outputbus_)~71d539.md) — Returns connection information about a node’s output bus.
