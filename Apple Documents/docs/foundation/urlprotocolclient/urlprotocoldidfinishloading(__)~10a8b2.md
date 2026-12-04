---
title: "urlProtocolDidFinishLoading(_:)"
path: /documentation/foundation/urlprotocolclient/urlprotocoldidfinishloading(_:)
url: https://developer.apple.com/documentation/foundation/urlprotocolclient/urlprotocoldidfinishloading(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlProtocolDidFinishLoading(_:)

*Instance Method*

Tells the client that the protocol implementation has finished loading.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urlProtocolDidFinishLoading(_ protocol: URLProtocol)
```

## Parameters

- `protocol`: The URL protocol object sending the message.

## See Also

### Indicating loading progress or failure

- [`urlProtocol(_:didFailWithError:)`](urlprotocol(__didfailwitherror_)~62cd45.md) — Tells the client that the load request failed due to an error.
- [`urlProtocol(_:didLoad:)`](urlprotocol(__didload_)~07b6f7.md) — Tells the client that the protocol implementation has loaded some data.
