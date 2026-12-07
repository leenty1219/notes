---
title: "NSXPCInterface"
path: /documentation/foundation/nsxpcinterface
url: https://developer.apple.com/documentation/foundation/nsxpcinterface
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSXPCInterface

*Class*

An interface that may be sent to an exported object or remote object proxy.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSXPCInterface
```

## Overview

This object holds all information about the interface of an exported object or remote object proxy. It describes what messages are allowed, what kinds of objects are allowed as arguments, what the signature of any reply blocks are, and information about additional proxy objects.

## Topics

### Initializers

- [`init(with:)`](nsxpcinterface/init(with_)~834660.md) — Returns an NSXPCInterface instance for a given protocol.
- [`init(withProtocol:)`](nsxpcinterface/init(withprotocol_)~bbd593.md)

### Instance Properties

- [`protocol`](nsxpcinterface/protocol.md) — The Objective-C protocol that this interface is based on.

### Instance Methods

- [`classes(for:argumentIndex:ofReply:)`](nsxpcinterface/classes(for_argumentindex_ofreply_)~8cc970.md) — Returns the current list of allowed classes that can appear within the specified collection object argument to the specified method.
- [`forSelector(_:argumentIndex:ofReply:)`](nsxpcinterface/forselector(__argumentindex_ofreply_)~863da1.md) — Returns the interface previously set for the specified selector and parameter.
- [`setClasses(_:for:argumentIndex:ofReply:)`](nsxpcinterface/setclasses(__for_argumentindex_ofreply_)~23394e.md) — Sets the classes that can appear within the (numerically) specified collection object argument to the specified method.
- [`setInterface(_:for:argumentIndex:ofReply:)`](nsxpcinterface/setinterface(__for_argumentindex_ofreply_)~67b99a.md) — Configures a specific parameter of a method to be sent as a proxy object instead of copied.
- [`setXPCType(_:for:argumentIndex:ofReply:)`](nsxpcinterface/setxpctype(__for_argumentindex_ofreply_)~d8c53d.md)
- [`xpcType(for:argumentIndex:ofReply:)`](nsxpcinterface/xpctype(for_argumentindex_ofreply_)~f8092c.md)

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

## See Also

### XPC Client

- [`NSXPCProxyCreating`](nsxpcproxycreating.md) — Methods for creating new proxy objects.
- [`NSXPCConnection`](nsxpcconnection.md) — A bidirectional communication channel between two processes.
- [`NSXPCCoder`](nsxpccoder.md) — A coder that encodes and decodes objects that your app sends over an XPC connection.
