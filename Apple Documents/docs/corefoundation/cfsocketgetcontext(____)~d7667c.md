---
title: "CFSocketGetContext(_:_:)"
path: /documentation/corefoundation/cfsocketgetcontext(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketgetcontext(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketGetContext(_:_:)

*Function*

Returns the context information for a CFSocket object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketGetContext(_ s: CFSocket!, _ context: UnsafeMutablePointer<CFSocketContext>!)
```

## Parameters

- `s`: The CFSocket object to examine.
- `context`: A pointer to the structure into which the context information for `s` is to be copied. The information being returned is usually the same information you passed to [`CFSocketCreate(_:_:_:_:_:_:_:)`](cfsocketcreate(______________)~12043e.md), [`CFSocketCreateConnectedToSocketSignature(_:_:_:_:_:_:)`](cfsocketcreateconnectedtosocketsignature(____________)~5d374a.md), [`CFSocketCreateWithNative(_:_:_:_:_:)`](cfsocketcreatewithnative(__________)~f99975.md), or [`CFSocketCreateWithSocketSignature(_:_:_:_:_:)`](cfsocketcreatewithsocketsignature(__________)~85423b.md) when creating the CFSocket object. However, if [`CFSocketCreateWithNative(_:_:_:_:_:)`](cfsocketcreatewithnative(__________)~f99975.md) returned a cached CFSocket object instead of creating a new object, `context` is filled with information from the original CFSocket object instead of the information you passed to the function.

## Discussion

The context version number for CFSocket is currently 0. Before calling this function, you need to initialize the `version` member of `context` to 0.

## See Also

### Configuring Sockets

- [`CFSocketCopyAddress(_:)`](cfsocketcopyaddress(__)~da4ced.md) — Returns the local address of a CFSocket object.
- [`CFSocketCopyPeerAddress(_:)`](cfsocketcopypeeraddress(__)~927ead.md) — Returns the remote address to which a CFSocket object is connected.
- [`CFSocketDisableCallBacks(_:_:)`](cfsocketdisablecallbacks(____)~1ab420.md) — Disables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketEnableCallBacks(_:_:)`](cfsocketenablecallbacks(____)~ea5426.md) — Enables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketGetNative(_:)`](cfsocketgetnative(__)~5446a8.md) — Returns the native socket associated with a CFSocket object.
- [`CFSocketGetSocketFlags(_:)`](cfsocketgetsocketflags(__)~1d1e52.md) — Returns flags that control certain behaviors of a CFSocket object.
- [`CFSocketSetAddress(_:_:)`](cfsocketsetaddress(____)~eb088f.md) — Binds a local address to a CFSocket object and configures it for listening.
- [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md) — Sets flags that control certain behaviors of a CFSocket object.
