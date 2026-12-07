---
title: "httpShouldUsePipelining"
path: /documentation/foundation/urlsessionconfiguration/httpshouldusepipelining
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/httpshouldusepipelining
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 18.4), iPadOS 7.0+ (deprecated 18.4), Mac Catalyst 13.1+ (deprecated 18.4), macOS 10.9+ (deprecated 15.4), tvOS 9.0+ (deprecated 18.4), visionOS 1.0+ (deprecated 2.4), watchOS 2.0+ (deprecated 11.4)"
---

# httpShouldUsePipelining

*Instance Property*

A Boolean value that determines whether the session should use HTTP pipelining.

**Availability:** iOS 7.0+ (deprecated 18.4), iPadOS 7.0+ (deprecated 18.4), Mac Catalyst 13.1+ (deprecated 18.4), macOS 10.9+ (deprecated 15.4), tvOS 9.0+ (deprecated 18.4), visionOS 1.0+ (deprecated 2.4), watchOS 2.0+ (deprecated 11.4)

```swift
var httpShouldUsePipelining: Bool { get set }
```

## Discussion

This property determines whether tasks within sessions based on this configuration should use HTTP pipelining. You can also enable pipelining on a per-task basis by creating the task with an [`NSURLRequest`](../nsurlrequest.md) object.

The default value is [`false`](../../swift/false.md).

HTTP/2 and later ignore this property. HTTP/1.1 only considers this property in the classic loading mode ([`usesClassicLoadingMode`](usesclassicloadingmode.md)).

## See Also

### Setting HTTP policy and proxy properties

- [`httpMaximumConnectionsPerHost`](httpmaximumconnectionsperhost.md) — The maximum number of simultaneous HTTP/1.1 connections to make to a given host.
- [`proxyConfigurations`](proxyconfigurations.md) — An array of proxy configuration objects containing information about the proxies to use within this session.
- [`connectionProxyDictionary`](connectionproxydictionary.md) — A dictionary containing information about the proxy to use within this session.
