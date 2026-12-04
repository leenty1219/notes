---
title: "httpShouldUsePipelining"
path: /documentation/foundation/nsurlrequest/httpshouldusepipelining
url: https://developer.apple.com/documentation/foundation/nsurlrequest/httpshouldusepipelining
kind: property
module: Foundation
platforms: "iOS 4.0+ (deprecated 18.4), iPadOS 4.0+ (deprecated 18.4), Mac Catalyst 13.1+ (deprecated 18.4), macOS 10.7+ (deprecated 15.4), tvOS 9.0+ (deprecated 18.4), visionOS 1.0+ (deprecated 2.4), watchOS 2.0+ (deprecated 11.4)"
---

# httpShouldUsePipelining

*Instance Property*

A Boolean value that indicates whether the request should continue transmitting data before receiving a response from an earlier transmission.

**Availability:** iOS 4.0+ (deprecated 18.4), iPadOS 4.0+ (deprecated 18.4), Mac Catalyst 13.1+ (deprecated 18.4), macOS 10.7+ (deprecated 15.4), tvOS 9.0+ (deprecated 18.4), visionOS 1.0+ (deprecated 2.4), watchOS 2.0+ (deprecated 11.4)

```swift
var httpShouldUsePipelining: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the request should continue transmitting data; otherwise, [`false`](../../swift/false.md).

## See Also

### Related Documentation

- [`httpShouldUsePipelining`](../nsmutableurlrequest/httpshouldusepipelining.md) — A Boolean value that indicates whether the request can continue transmitting data before receiving a response from an earlier transmission. *(deprecated)*

### Controlling request behavior

- [`timeoutInterval`](timeoutinterval.md) — The request’s timeout interval, in seconds.
- [`httpShouldHandleCookies`](httpshouldhandlecookies.md) — A Boolean value that indicates whether the default cookie handling will be used for this request.
- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that indicates whether the request is allowed to use the cellular radio (if present).
