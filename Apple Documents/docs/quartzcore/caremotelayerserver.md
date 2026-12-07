---
title: "CARemoteLayerServer"
path: /documentation/quartzcore/caremotelayerserver
url: https://developer.apple.com/documentation/quartzcore/caremotelayerserver
kind: class
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.7+"
---

# CARemoteLayerServer

*Class*

A legacy class for cross-process rendering.

**Availability:** Mac Catalyst 13.1+, macOS 10.7+

```swift
class CARemoteLayerServer
```

## Overview

`CARemoteLaterServer` is a legacy class for cross-process rendering. [`IOSurfaceCreateMachPort(_:)`](../iosurface/iosurfacecreatemachport(__)~76fad4.md) and [`IOSurfaceCreateXPCObject(_:)`](../iosurface/iosurfacecreatexpcobject(__)~70a6ad.md), available with [`IOSurface`](../iosurface/iosurface.md), offer an improved way to perform cross-process rendering.

## Topics

### Creating a Server

- [`serverPort`](caremotelayerserver/serverport.md) — The port number of the server.

### Getting a Server Instance

- [`shared()`](caremotelayerserver/shared().md) — Returns the (singleton) instance of the shared remote layer server.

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

- [`CARemoteLayerClient`](caremotelayerclient.md) — A legacy class for cross-process rendering.
