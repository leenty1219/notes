---
title: "urlProtocol(_:cachedResponseIsValid:)"
path: /documentation/foundation/urlprotocolclient/urlprotocol(_:cachedresponseisvalid:)
url: https://developer.apple.com/documentation/foundation/urlprotocolclient/urlprotocol(_:cachedresponseisvalid:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlProtocol(_:cachedResponseIsValid:)

*Instance Method*

Tells the client that a cached response is valid.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urlProtocol(_ protocol: URLProtocol, cachedResponseIsValid cachedResponse: CachedURLResponse)
```

## Parameters

- `protocol`: The URL protocol object sending the message.
- `cachedResponse`: The cached response whose validity is being communicated.
