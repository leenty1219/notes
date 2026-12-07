---
title: "urlProtocol(_:didCancel:)"
path: /documentation/foundation/urlprotocolclient/urlprotocol(_:didcancel:)
url: https://developer.apple.com/documentation/foundation/urlprotocolclient/urlprotocol(_:didcancel:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlProtocol(_:didCancel:)

*Instance Method*

Tells the client that an authentication challenge has been canceled.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urlProtocol(_ protocol: URLProtocol, didCancel challenge: URLAuthenticationChallenge)
```

## Parameters

- `protocol`: The URL protocol object sending the message.
- `challenge`: The authentication challenge that was canceled.

## See Also

### Handling authentication challenges

- [`urlProtocol(_:didReceive:)`](urlprotocol(__didreceive_)~6dab3b.md) — Tells the client that the URL Loading System received an authentication challenge.
