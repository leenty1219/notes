---
title: "CFSocketEnableCallBacks(_:_:)"
path: /documentation/corefoundation/cfsocketenablecallbacks(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketenablecallbacks(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketEnableCallBacks(_:_:)

*Function*

Enables the callback function of a CFSocket object for certain types of socket activity.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketEnableCallBacks(_ s: CFSocket!, _ callBackTypes: CFOptionFlags)
```

## Parameters

- `s`: The CFSocket object to modify.
- `callBackTypes`: A bitwise-OR combination of CFSocket activity types that should cause the callback function of `s` to be called. See [`CFSocketCallBackType`](cfsocketcallbacktype.md) for a list of callback types.

## Discussion

If a callback type is not automatically reenabled, you can use this function to enable the callback (once).

This call does not affect whether the callback type will be automatically reenabled in the future; use [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md) if you want to set a callback type to be reenabled automatically.

Be sure to enable only callback types that your CFSocket object actually possesses and has requested when creating the CFSocket object; the result of enabling other callback types is undefined.

## See Also

### Configuring Sockets

- [`CFSocketCopyAddress(_:)`](cfsocketcopyaddress(__)~da4ced.md) — Returns the local address of a CFSocket object.
- [`CFSocketCopyPeerAddress(_:)`](cfsocketcopypeeraddress(__)~927ead.md) — Returns the remote address to which a CFSocket object is connected.
- [`CFSocketDisableCallBacks(_:_:)`](cfsocketdisablecallbacks(____)~1ab420.md) — Disables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketGetContext(_:_:)`](cfsocketgetcontext(____)~d7667c.md) — Returns the context information for a CFSocket object.
- [`CFSocketGetNative(_:)`](cfsocketgetnative(__)~5446a8.md) — Returns the native socket associated with a CFSocket object.
- [`CFSocketGetSocketFlags(_:)`](cfsocketgetsocketflags(__)~1d1e52.md) — Returns flags that control certain behaviors of a CFSocket object.
- [`CFSocketSetAddress(_:_:)`](cfsocketsetaddress(____)~eb088f.md) — Binds a local address to a CFSocket object and configures it for listening.
- [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md) — Sets flags that control certain behaviors of a CFSocket object.
