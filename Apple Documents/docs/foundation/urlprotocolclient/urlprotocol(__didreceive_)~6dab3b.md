---
title: "urlProtocol(_:didReceive:)"
path: /documentation/foundation/urlprotocolclient/urlprotocol(_:didreceive:)
url: https://developer.apple.com/documentation/foundation/urlprotocolclient/urlprotocol(_:didreceive:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlProtocol(_:didReceive:)

*Instance Method*

Tells the client that the URL Loading System received an authentication challenge.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urlProtocol(_ protocol: URLProtocol, didReceive challenge: URLAuthenticationChallenge)
```

## Parameters

- `protocol`: The URL protocol object sending the message.
- `challenge`: The authentication challenge that has been received.

## Discussion

The protocol client guarantees that it will answer the request on the same thread that called this method. The client may add a default credential to the challenge it issues to the connection delegate, if `protocol` did not provide one.

## See Also

### Handling authentication challenges

- [`urlProtocol(_:didCancel:)`](urlprotocol(__didcancel_)~e04182.md) — Tells the client that an authentication challenge has been canceled.
