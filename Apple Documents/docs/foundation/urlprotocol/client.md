---
title: "client"
path: /documentation/foundation/urlprotocol/client
url: https://developer.apple.com/documentation/foundation/urlprotocol/client
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# client

*Instance Property*

The object the protocol uses to communicate with the URL loading system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var client: (any URLProtocolClient)? { get }
```

## See Also

### Getting protocol attributes

- [`cachedResponse`](cachedresponse.md) — The protocol’s cached response.
- [`URLProtocolClient`](../urlprotocolclient.md) — The interface used by [`URLProtocol`](../urlprotocol.md) subclasses to communicate with the URL Loading System.
- [`request`](request.md) — The protocol’s request.
- [`task`](task.md) — The protocol’s task.
