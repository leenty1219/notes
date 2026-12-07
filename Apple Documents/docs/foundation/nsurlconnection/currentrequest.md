---
title: "currentRequest"
path: /documentation/foundation/nsurlconnection/currentrequest
url: https://developer.apple.com/documentation/foundation/nsurlconnection/currentrequest
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# currentRequest

*Instance Property*

The current connection request.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var currentRequest: URLRequest { get }
```

## Discussion

As the connection performs the load, the request may change as a result of protocol canonicalization or due to following redirects. This property provides the current value of the request.

## See Also

### Connection URL Information

- [`originalRequest`](originalrequest.md) — A deep copy of the original connection request.
