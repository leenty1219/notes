---
title: "endpoint"
path: /documentation/foundation/nsxpclistener/endpoint
url: https://developer.apple.com/documentation/foundation/nsxpclistener/endpoint
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# endpoint

*Instance Property*

Returns an endpoint object that may be sent over an existing connection.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var endpoint: NSXPCListenerEndpoint { get }
```

## Discussion

The receiver of the endpoint can use this object to create a new connection to this [`NSXPCListener`](../nsxpclistener.md) object. The resulting `NSXPCListenerEndpoint` object uniquely names this listener object across connections.

## See Also

### Related Documentation

- [Daemons and Services Programming Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/Introduction.html#//apple_ref/doc/uid/10000172i)
