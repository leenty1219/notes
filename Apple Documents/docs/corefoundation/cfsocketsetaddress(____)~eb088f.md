---
title: "CFSocketSetAddress(_:_:)"
path: /documentation/corefoundation/cfsocketsetaddress(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketsetaddress(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketSetAddress(_:_:)

*Function*

Binds a local address to a CFSocket object and configures it for listening.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketSetAddress(_ s: CFSocket!, _ address: CFData!) -> CFSocketError
```

## Parameters

- `s`: The CFSocket object to modify.
- `address`: A CFData object containing a `struct sockaddr` appropriate for the protocol family of `s` (`struct sockaddr_in` or `struct sockaddr_in6`, for example). This data object is used only for the duration of the function call.

## Return Value

An error code indicating success or failure.

## Discussion

This function binds the socket by calling bind, and if the socket supports it, configures the socket for listening by calling listen with a backlog of 256.

Once `s` is bound to `address`, depending on the socket’s protocol, other processes and computers can connect to `s`.

## See Also

### Configuring Sockets

- [`CFSocketCopyAddress(_:)`](cfsocketcopyaddress(__)~da4ced.md) — Returns the local address of a CFSocket object.
- [`CFSocketCopyPeerAddress(_:)`](cfsocketcopypeeraddress(__)~927ead.md) — Returns the remote address to which a CFSocket object is connected.
- [`CFSocketDisableCallBacks(_:_:)`](cfsocketdisablecallbacks(____)~1ab420.md) — Disables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketEnableCallBacks(_:_:)`](cfsocketenablecallbacks(____)~ea5426.md) — Enables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketGetContext(_:_:)`](cfsocketgetcontext(____)~d7667c.md) — Returns the context information for a CFSocket object.
- [`CFSocketGetNative(_:)`](cfsocketgetnative(__)~5446a8.md) — Returns the native socket associated with a CFSocket object.
- [`CFSocketGetSocketFlags(_:)`](cfsocketgetsocketflags(__)~1d1e52.md) — Returns flags that control certain behaviors of a CFSocket object.
- [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md) — Sets flags that control certain behaviors of a CFSocket object.
