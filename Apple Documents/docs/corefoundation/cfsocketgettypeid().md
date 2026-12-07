---
title: "CFSocketGetTypeID()"
path: /documentation/corefoundation/cfsocketgettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfsocketgettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketGetTypeID()

*Function*

Returns the type identifier for the CFSocket opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFSocket opaque type.

## See Also

### Using Sockets

- [`CFSocketConnectToAddress(_:_:_:)`](cfsocketconnecttoaddress(______)~7a72a5.md) — Opens a connection to a remote socket.
- [`CFSocketCreateRunLoopSource(_:_:_:)`](cfsocketcreaterunloopsource(______)~6ef9db.md) — Creates a CFRunLoopSource object for a CFSocket object.
- [`CFSocketInvalidate(_:)`](cfsocketinvalidate(__)~eebe67.md) — Invalidates a CFSocket object, stopping it from sending or receiving any more messages.
- [`CFSocketIsValid(_:)`](cfsocketisvalid(__)~45e656.md) — Returns a Boolean value that indicates whether a CFSocket object is valid and able to send or receive messages.
- [`CFSocketSendData(_:_:_:_:)`](cfsocketsenddata(________)~46f0ba.md) — Sends data over a CFSocket object.
