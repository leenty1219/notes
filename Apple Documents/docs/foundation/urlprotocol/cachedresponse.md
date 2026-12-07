---
title: "cachedResponse"
path: /documentation/foundation/urlprotocol/cachedresponse
url: https://developer.apple.com/documentation/foundation/urlprotocol/cachedresponse
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cachedResponse

*Instance Property*

The protocol’s cached response.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var cachedResponse: CachedURLResponse? { get }
```

## Discussion

If not overridden in a subclass, this method returns the cached response stored at initialization time.

## See Also

### Getting protocol attributes

- [`client`](client.md) — The object the protocol uses to communicate with the URL loading system.
- [`URLProtocolClient`](../urlprotocolclient.md) — The interface used by [`URLProtocol`](../urlprotocol.md) subclasses to communicate with the URL Loading System.
- [`request`](request.md) — The protocol’s request.
- [`task`](task.md) — The protocol’s task.
