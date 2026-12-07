---
title: "remoteObjectProxyWithErrorHandler(_:)"
path: /documentation/foundation/nsxpcconnection/remoteobjectproxywitherrorhandler(_:)
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/remoteobjectproxywitherrorhandler(_:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remoteObjectProxyWithErrorHandler(_:)

*Instance Method*

Returns a proxy for the remote object (that is, the object exported from the other side of this connection) with the specified error handler.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remoteObjectProxyWithErrorHandler(_ handler: @escaping (any Error) -> Void) -> Any
```

## Discussion

See descriptions in [`NSXPCProxyCreating`](../nsxpcproxycreating.md) for more details.

## See Also

### Working with proxy objects

- [`synchronousRemoteObjectProxyWithErrorHandler(_:)`](synchronousremoteobjectproxywitherrorhandler(__)~406bce.md) — Returns a proxy that makes a synchronous IPC call instead of the default async behavior.
