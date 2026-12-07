---
title: "netServiceBrowser(_:didRemove:moreComing:)"
path: /documentation/foundation/netservicebrowserdelegate/netservicebrowser(_:didremove:morecoming:)
url: https://developer.apple.com/documentation/foundation/netservicebrowserdelegate/netservicebrowser(_:didremove:morecoming:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netServiceBrowser(_:didRemove:moreComing:)

*Instance Method*

Tells the delegate a service has disappeared or has become unavailable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netServiceBrowser(_ browser: NetServiceBrowser, didRemove service: NetService, moreComing: Bool)
```

## Parameters

- `browser`: Sender of this delegate message.
- `service`: Network service that has become unavailable.
- `moreComing`: [`true`](../../swift/true.md) when `netServiceBrowser` is waiting for additional services. [`false`](../../swift/false.md) when there are no additional services.

## Discussion

The delegate uses this message to compile a list of unavailable services. It should wait until `moreServicesComing` is [`false`](../../swift/false.md) to do a bulk update of user interface elements.

## See Also

### Using Network Service Browsers

- [`netServiceBrowser(_:didFindDomain:moreComing:)`](netservicebrowser(__didfinddomain_morecoming_)~2ed876.md) — Tells the delegate the sender found a domain.
- [`netServiceBrowser(_:didRemoveDomain:moreComing:)`](netservicebrowser(__didremovedomain_morecoming_)~d67dd2.md) — Tells the delegate the a domain has disappeared or has become unavailable.
- [`netServiceBrowser(_:didFind:moreComing:)`](netservicebrowser(__didfind_morecoming_)~4f5a0e.md) — Tells the delegate the sender found a service.
- [`netServiceBrowserWillSearch(_:)`](netservicebrowserwillsearch(__)~2f0f0c.md) — Tells the delegate that a search is commencing.
- [`netServiceBrowser(_:didNotSearch:)`](netservicebrowser(__didnotsearch_)~fc693d.md) — Tells the delegate that a search was not successful.
- [`netServiceBrowserDidStopSearch(_:)`](netservicebrowserdidstopsearch(__)~dbfb09.md) — Tells the delegate that a search was stopped.
