---
title: "httpShouldHandleCookies"
path: /documentation/foundation/nsurlrequest/httpshouldhandlecookies
url: https://developer.apple.com/documentation/foundation/nsurlrequest/httpshouldhandlecookies
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpShouldHandleCookies

*Instance Property*

A Boolean value that indicates whether the default cookie handling will be used for this request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpShouldHandleCookies: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the default cookie handling will be used for this request, [`false`](../../swift/false.md) otherwise. The default is [`true`](../../swift/true.md).

## See Also

### Related Documentation

- [`httpShouldHandleCookies`](../nsmutableurlrequest/httpshouldhandlecookies.md) — A Boolean value that indicates whether the request should use the default cookie handling for the request.

### Controlling request behavior

- [`timeoutInterval`](timeoutinterval.md) — The request’s timeout interval, in seconds.
- [`httpShouldUsePipelining`](httpshouldusepipelining.md) — A Boolean value that indicates whether the request should continue transmitting data before receiving a response from an earlier transmission. *(deprecated)*
- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that indicates whether the request is allowed to use the cellular radio (if present).
