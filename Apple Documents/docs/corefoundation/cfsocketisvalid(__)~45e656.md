---
title: "CFSocketIsValid(_:)"
path: /documentation/corefoundation/cfsocketisvalid(_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketisvalid(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketIsValid(_:)

*Function*

Returns a Boolean value that indicates whether a CFSocket object is valid and able to send or receive messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketIsValid(_ s: CFSocket!) -> Bool
```

## Parameters

- `s`: The CFSocket object to examine.

## Return Value

`true` if `s` can be used for communication, otherwise `false`.

## See Also

### Using Sockets

- [`CFSocketConnectToAddress(_:_:_:)`](cfsocketconnecttoaddress(______)~7a72a5.md) — Opens a connection to a remote socket.
- [`CFSocketCreateRunLoopSource(_:_:_:)`](cfsocketcreaterunloopsource(______)~6ef9db.md) — Creates a CFRunLoopSource object for a CFSocket object.
- [`CFSocketGetTypeID()`](cfsocketgettypeid().md) — Returns the type identifier for the CFSocket opaque type.
- [`CFSocketInvalidate(_:)`](cfsocketinvalidate(__)~eebe67.md) — Invalidates a CFSocket object, stopping it from sending or receiving any more messages.
- [`CFSocketSendData(_:_:_:_:)`](cfsocketsenddata(________)~46f0ba.md) — Sends data over a CFSocket object.
