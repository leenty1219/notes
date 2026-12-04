---
title: "allowsCellularAccess"
path: /documentation/foundation/nsurlrequest/allowscellularaccess
url: https://developer.apple.com/documentation/foundation/nsurlrequest/allowscellularaccess
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowsCellularAccess

*Instance Property*

A Boolean value that indicates whether the request is allowed to use the cellular radio (if present).

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allowsCellularAccess: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the cellular radio can be used; [`false`](../../swift/false.md) otherwise.

## See Also

### Related Documentation

- [`allowsCellularAccess`](../nsmutableurlrequest/allowscellularaccess.md) — A Boolean value that indicates whether a connection can use the device’s cellular network (if present).

### Controlling request behavior

- [`timeoutInterval`](timeoutinterval.md) — The request’s timeout interval, in seconds.
- [`httpShouldHandleCookies`](httpshouldhandlecookies.md) — A Boolean value that indicates whether the default cookie handling will be used for this request.
- [`httpShouldUsePipelining`](httpshouldusepipelining.md) — A Boolean value that indicates whether the request should continue transmitting data before receiving a response from an earlier transmission. *(deprecated)*
