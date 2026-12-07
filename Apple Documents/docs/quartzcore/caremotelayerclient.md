---
title: "CARemoteLayerClient"
path: /documentation/quartzcore/caremotelayerclient
url: https://developer.apple.com/documentation/quartzcore/caremotelayerclient
kind: class
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.7+"
---

# CARemoteLayerClient

*Class*

A legacy class for cross-process rendering.

**Availability:** Mac Catalyst 13.1+, macOS 10.7+

```swift
class CARemoteLayerClient
```

## Overview

`CARemoteLaterClient` is a legacy class for cross-process rendering. [`IOSurfaceCreateMachPort(_:)`](../iosurface/iosurfacecreatemachport(__)~76fad4.md) and [`IOSurfaceCreateXPCObject(_:)`](../iosurface/iosurfacecreatexpcobject(__)~70a6ad.md), available with [`IOSurface`](../iosurface/iosurface.md), offer an improved way to perform cross-process rendering.

## Topics

### Creating a Client

- [`init(serverPort:)`](caremotelayerclient/init(serverport_)~7830ad.md) — Creates a layer client from a server port.

### Retrieving Client Properties

- [`clientId`](caremotelayerclient/clientid.md) — The ID of the remote layer client.
- [`layer`](caremotelayerclient/layer.md) — The layer associated with the remote client.

### Invalidating a Client

- [`invalidate()`](caremotelayerclient/invalidate().md) — Invalidates a remote layer client.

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

### Remote Display of Layer Content

- [`CARemoteLayerServer`](caremotelayerserver.md) — A legacy class for cross-process rendering.
