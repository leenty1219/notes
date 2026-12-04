---
title: "urlProtocol(_:didLoad:)"
path: /documentation/foundation/urlprotocolclient/urlprotocol(_:didload:)
url: https://developer.apple.com/documentation/foundation/urlprotocolclient/urlprotocol(_:didload:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlProtocol(_:didLoad:)

*Instance Method*

Tells the client that the protocol implementation has loaded some data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urlProtocol(_ protocol: URLProtocol, didLoad data: Data)
```

## Parameters

- `protocol`: The URL protocol object sending the message.
- `data`: The data being made available.

## Discussion

The data object must contain only new data loaded since the previous invocation of this method.

## See Also

### Indicating loading progress or failure

- [`urlProtocol(_:didFailWithError:)`](urlprotocol(__didfailwitherror_)~62cd45.md) — Tells the client that the load request failed due to an error.
- [`urlProtocolDidFinishLoading(_:)`](urlprotocoldidfinishloading(__)~10a8b2.md) — Tells the client that the protocol implementation has finished loading.
