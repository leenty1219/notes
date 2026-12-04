---
title: "synchronousRemoteObjectProxyWithErrorHandler(_:)"
path: /documentation/foundation/nsxpcconnection/synchronousremoteobjectproxywitherrorhandler(_:)
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/synchronousremoteobjectproxywitherrorhandler(_:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# synchronousRemoteObjectProxyWithErrorHandler(_:)

*Instance Method*

Returns a proxy that makes a synchronous IPC call instead of the default async behavior.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func synchronousRemoteObjectProxyWithErrorHandler(_ handler: @escaping (any Error) -> Void) -> Any
```

## Discussion

The error handler block and reply block will be invoked on the calling thread before the message to the proxy returns, instead of on the queue for the connection.

## See Also

### Working with proxy objects

- [`remoteObjectProxyWithErrorHandler(_:)`](remoteobjectproxywitherrorhandler(__)~0ff384.md) — Returns a proxy for the remote object (that is, the object exported from the other side of this connection) with the specified error handler.
