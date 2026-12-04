---
title: "urlProtocol(_:didFailWithError:)"
path: /documentation/foundation/urlprotocolclient/urlprotocol(_:didfailwitherror:)
url: https://developer.apple.com/documentation/foundation/urlprotocolclient/urlprotocol(_:didfailwitherror:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlProtocol(_:didFailWithError:)

*Instance Method*

Tells the client that the load request failed due to an error.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urlProtocol(_ protocol: URLProtocol, didFailWithError error: any Error)
```

## Parameters

- `protocol`: The URL protocol object sending the message.
- `error`: The error that caused the failure of the load request.

## See Also

### Indicating loading progress or failure

- [`urlProtocol(_:didLoad:)`](urlprotocol(__didload_)~07b6f7.md) — Tells the client that the protocol implementation has loaded some data.
- [`urlProtocolDidFinishLoading(_:)`](urlprotocoldidfinishloading(__)~10a8b2.md) — Tells the client that the protocol implementation has finished loading.
