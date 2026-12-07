---
title: "CFSocketConnectToAddress(_:_:_:)"
path: /documentation/corefoundation/cfsocketconnecttoaddress(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketconnecttoaddress(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketConnectToAddress(_:_:_:)

*Function*

Opens a connection to a remote socket.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketConnectToAddress(_ s: CFSocket!, _ address: CFData!, _ timeout: CFTimeInterval) -> CFSocketError
```

## Parameters

- `s`: The CFSocket object with which to connect to `address`.
- `address`: A CFData object containing a `struct sockaddr` appropriate for the protocol family of `s` (`struct sockaddr_in` or `struct sockaddr_in6`, for example), indicating the remote address to which to connect. This data object is used only for the duration of the function call.
- `timeout`: The time to wait for a connection to succeed. If a negative value is used, this function does not wait for the connection and instead lets the connection attempt happen in the background. If `s` requested a `kCFSocketConnectCallBack`, you will receive a callback when the background connection succeeds or fails.

## Return Value

An error code indicating success or failure of the connection attempt.

## See Also

### Using Sockets

- [`CFSocketCreateRunLoopSource(_:_:_:)`](cfsocketcreaterunloopsource(______)~6ef9db.md) — Creates a CFRunLoopSource object for a CFSocket object.
- [`CFSocketGetTypeID()`](cfsocketgettypeid().md) — Returns the type identifier for the CFSocket opaque type.
- [`CFSocketInvalidate(_:)`](cfsocketinvalidate(__)~eebe67.md) — Invalidates a CFSocket object, stopping it from sending or receiving any more messages.
- [`CFSocketIsValid(_:)`](cfsocketisvalid(__)~45e656.md) — Returns a Boolean value that indicates whether a CFSocket object is valid and able to send or receive messages.
- [`CFSocketSendData(_:_:_:_:)`](cfsocketsenddata(________)~46f0ba.md) — Sends data over a CFSocket object.
