---
title: "CFSocketInvalidate(_:)"
path: /documentation/corefoundation/cfsocketinvalidate(_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketinvalidate(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketInvalidate(_:)

*Function*

Invalidates a CFSocket object, stopping it from sending or receiving any more messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketInvalidate(_ s: CFSocket!)
```

## Parameters

- `s`: The CFSocket object to invalidate.

## Discussion

You should always invalidate a socket object when you are through using it. Invalidating a CFSocket object prevents the object from sending or receiving any more messages, but does not release the socket object itself.

If a run loop source was created for `s`, the run loop source is invalidated.

If a release callback was specified in [`CFSocketContext`](cfsocketcontext.md) object, this function calls it to release the object in the  `info` field (which was provided when `s` was created).

By default, this call closes the underlying socket. If you have explicitly cleared the `kCFSocketCloseOnInvalidate` flag by calling [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md), you must close the socket yourself *after* calling this function.

## See Also

### Using Sockets

- [`CFSocketConnectToAddress(_:_:_:)`](cfsocketconnecttoaddress(______)~7a72a5.md) — Opens a connection to a remote socket.
- [`CFSocketCreateRunLoopSource(_:_:_:)`](cfsocketcreaterunloopsource(______)~6ef9db.md) — Creates a CFRunLoopSource object for a CFSocket object.
- [`CFSocketGetTypeID()`](cfsocketgettypeid().md) — Returns the type identifier for the CFSocket opaque type.
- [`CFSocketIsValid(_:)`](cfsocketisvalid(__)~45e656.md) — Returns a Boolean value that indicates whether a CFSocket object is valid and able to send or receive messages.
- [`CFSocketSendData(_:_:_:_:)`](cfsocketsenddata(________)~46f0ba.md) — Sends data over a CFSocket object.
