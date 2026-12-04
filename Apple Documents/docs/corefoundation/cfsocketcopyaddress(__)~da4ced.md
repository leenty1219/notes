---
title: "CFSocketCopyAddress(_:)"
path: /documentation/corefoundation/cfsocketcopyaddress(_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketcopyaddress(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketCopyAddress(_:)

*Function*

Returns the local address of a CFSocket object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketCopyAddress(_ s: CFSocket!) -> CFData!
```

## Parameters

- `s`: The CFSocket object to examine.

## Return Value

The local address, stored as a `struct sockaddr` appropriate for the protocol family (`struct sockaddr_in` or `struct sockaddr_in6`, for example) in a CFData object, of `s`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Configuring Sockets

- [`CFSocketCopyPeerAddress(_:)`](cfsocketcopypeeraddress(__)~927ead.md) — Returns the remote address to which a CFSocket object is connected.
- [`CFSocketDisableCallBacks(_:_:)`](cfsocketdisablecallbacks(____)~1ab420.md) — Disables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketEnableCallBacks(_:_:)`](cfsocketenablecallbacks(____)~ea5426.md) — Enables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketGetContext(_:_:)`](cfsocketgetcontext(____)~d7667c.md) — Returns the context information for a CFSocket object.
- [`CFSocketGetNative(_:)`](cfsocketgetnative(__)~5446a8.md) — Returns the native socket associated with a CFSocket object.
- [`CFSocketGetSocketFlags(_:)`](cfsocketgetsocketflags(__)~1d1e52.md) — Returns flags that control certain behaviors of a CFSocket object.
- [`CFSocketSetAddress(_:_:)`](cfsocketsetaddress(____)~eb088f.md) — Binds a local address to a CFSocket object and configures it for listening.
- [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md) — Sets flags that control certain behaviors of a CFSocket object.
