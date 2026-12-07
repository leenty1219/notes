---
title: "CFSocketGetSocketFlags(_:)"
path: /documentation/corefoundation/cfsocketgetsocketflags(_:)
url: https://developer.apple.com/documentation/corefoundation/cfsocketgetsocketflags(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketGetSocketFlags(_:)

*Function*

Returns flags that control certain behaviors of a CFSocket object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSocketGetSocketFlags(_ s: CFSocket!) -> CFOptionFlags
```

## Parameters

- `s`: The CFSocket to examine.

## Return Value

A bitwise-OR combination of flags controlling the behavior of `s`. See [CFSocket Flags](1560944-cfsocket-flags.md) for the list of available flags.

## Discussion

See [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md) for details on what the flags of a CFSocket mean.

## See Also

### Configuring Sockets

- [`CFSocketCopyAddress(_:)`](cfsocketcopyaddress(__)~da4ced.md) — Returns the local address of a CFSocket object.
- [`CFSocketCopyPeerAddress(_:)`](cfsocketcopypeeraddress(__)~927ead.md) — Returns the remote address to which a CFSocket object is connected.
- [`CFSocketDisableCallBacks(_:_:)`](cfsocketdisablecallbacks(____)~1ab420.md) — Disables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketEnableCallBacks(_:_:)`](cfsocketenablecallbacks(____)~ea5426.md) — Enables the callback function of a CFSocket object for certain types of socket activity.
- [`CFSocketGetContext(_:_:)`](cfsocketgetcontext(____)~d7667c.md) — Returns the context information for a CFSocket object.
- [`CFSocketGetNative(_:)`](cfsocketgetnative(__)~5446a8.md) — Returns the native socket associated with a CFSocket object.
- [`CFSocketSetAddress(_:_:)`](cfsocketsetaddress(____)~eb088f.md) — Binds a local address to a CFSocket object and configures it for listening.
- [`CFSocketSetSocketFlags(_:_:)`](cfsocketsetsocketflags(____)~1f17b3.md) — Sets flags that control certain behaviors of a CFSocket object.
