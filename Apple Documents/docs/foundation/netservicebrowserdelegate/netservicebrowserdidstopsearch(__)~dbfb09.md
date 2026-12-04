---
title: "netServiceBrowserDidStopSearch(_:)"
path: /documentation/foundation/netservicebrowserdelegate/netservicebrowserdidstopsearch(_:)
url: https://developer.apple.com/documentation/foundation/netservicebrowserdelegate/netservicebrowserdidstopsearch(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netServiceBrowserDidStopSearch(_:)

*Instance Method*

Tells the delegate that a search was stopped.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netServiceBrowserDidStopSearch(_ browser: NetServiceBrowser)
```

## Parameters

- `browser`: Sender of this delegate message.

## Discussion

When `netServiceBrowser` receives a [`stop()`](../netservicebrowser/stop().md) message from its client, `netServiceBrowser` sends a `netServiceBrowserDidStopSearch:` message to its delegate. The delegate then performs any necessary cleanup.

## See Also

### Related Documentation

- [`stop()`](../netservicebrowser/stop().md) — Halts a currently running search or resolution. *(deprecated)*

### Using Network Service Browsers

- [`netServiceBrowser(_:didFindDomain:moreComing:)`](netservicebrowser(__didfinddomain_morecoming_)~2ed876.md) — Tells the delegate the sender found a domain.
- [`netServiceBrowser(_:didRemoveDomain:moreComing:)`](netservicebrowser(__didremovedomain_morecoming_)~d67dd2.md) — Tells the delegate the a domain has disappeared or has become unavailable.
- [`netServiceBrowser(_:didFind:moreComing:)`](netservicebrowser(__didfind_morecoming_)~4f5a0e.md) — Tells the delegate the sender found a service.
- [`netServiceBrowser(_:didRemove:moreComing:)`](netservicebrowser(__didremove_morecoming_)~a7c880.md) — Tells the delegate a service has disappeared or has become unavailable.
- [`netServiceBrowserWillSearch(_:)`](netservicebrowserwillsearch(__)~2f0f0c.md) — Tells the delegate that a search is commencing.
- [`netServiceBrowser(_:didNotSearch:)`](netservicebrowser(__didnotsearch_)~fc693d.md) — Tells the delegate that a search was not successful.
