---
title: "connectCallBack"
path: /documentation/corefoundation/cfsocketcallbacktype/connectcallback
url: https://developer.apple.com/documentation/corefoundation/cfsocketcallbacktype/connectcallback
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# connectCallBack

*Type Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var connectCallBack: CFSocketCallBackType { get }
```

## Discussion

If a connection attempt is made in the background by calling [`CFSocketConnectToAddress(_:_:_:)`](../cfsocketconnecttoaddress(______)~7a72a5.md) or [`CFSocketCreateConnectedToSocketSignature(_:_:_:_:_:_:)`](../cfsocketcreateconnectedtosocketsignature(____________)~5d374a.md) with a negative timeout value, this callback type is made when the connect finishes. In this case the data argument is either `NULL` or a pointer to an `SInt32` error code, if the connect failed. This callback will never be sent more than once for a given socket.

## See Also

### Constants

- [`readCallBack`](readcallback.md) — The callback is called when data is available to be read or a new connection is waiting to be accepted. The data is not automatically read; the callback must read the data itself.
- [`acceptCallBack`](acceptcallback.md) — New connections will be automatically accepted and the callback is called with the data argument being a pointer to a [`CFSocketNativeHandle`](../cfsocketnativehandle.md) of the child socket. This callback is usable only with listening s...
- [`dataCallBack`](datacallback.md) — Incoming data will be read in chunks in the background and the callback is called with the data argument being a CFData object containing the read data.
- [`writeCallBack`](writecallback.md) — The callback is called when the socket is writable. This callback type may be useful when large amounts of data are being sent rapidly over the socket and you want a notification when there is space in the kernel buffers for more data.
