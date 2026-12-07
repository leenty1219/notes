---
title: "netServiceBrowser(_:didFind:moreComing:)"
path: /documentation/foundation/netservicebrowserdelegate/netservicebrowser(_:didfind:morecoming:)
url: https://developer.apple.com/documentation/foundation/netservicebrowserdelegate/netservicebrowser(_:didfind:morecoming:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netServiceBrowser(_:didFind:moreComing:)

*Instance Method*

Tells the delegate the sender found a service.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netServiceBrowser(_ browser: NetServiceBrowser, didFind service: NetService, moreComing: Bool)
```

## Parameters

- `browser`: Sender of this delegate message.
- `service`: Network service found by `netServiceBrowser`. The delegate can use this object to connect to and use the service.
- `moreComing`: [`true`](../../swift/true.md) when `netServiceBrowser` is waiting for additional services. [`false`](../../swift/false.md) when there are no additional services.

## Discussion

The delegate uses this message to compile a list of available services. It should wait until `moreServicesComing` is [`false`](../../swift/false.md) to do a bulk update of user interface elements.

### Special Considerations

If the delegate chooses to resolve `netService`, it should retain `netService` and set itself as that service’s delegate. The delegate should, therefore, release that service when it receives the [`netServiceDidResolveAddress(_:)`](../netservicedelegate/netservicedidresolveaddress(__)~0350cf.md) or [`netService(_:didNotResolve:)`](../netservicedelegate/netservice(__didnotresolve_)~20ceb9.md) delegate messages of the  [`NetService`](../netservice.md) class.

## See Also

### Related Documentation

- [`searchForServices(ofType:inDomain:)`](../netservicebrowser/searchforservices(oftype_indomain_)~e3bccc.md) — Starts a search for services of a particular type within a specific domain. *(deprecated)*

### Using Network Service Browsers

- [`netServiceBrowser(_:didFindDomain:moreComing:)`](netservicebrowser(__didfinddomain_morecoming_)~2ed876.md) — Tells the delegate the sender found a domain.
- [`netServiceBrowser(_:didRemoveDomain:moreComing:)`](netservicebrowser(__didremovedomain_morecoming_)~d67dd2.md) — Tells the delegate the a domain has disappeared or has become unavailable.
- [`netServiceBrowser(_:didRemove:moreComing:)`](netservicebrowser(__didremove_morecoming_)~a7c880.md) — Tells the delegate a service has disappeared or has become unavailable.
- [`netServiceBrowserWillSearch(_:)`](netservicebrowserwillsearch(__)~2f0f0c.md) — Tells the delegate that a search is commencing.
- [`netServiceBrowser(_:didNotSearch:)`](netservicebrowser(__didnotsearch_)~fc693d.md) — Tells the delegate that a search was not successful.
- [`netServiceBrowserDidStopSearch(_:)`](netservicebrowserdidstopsearch(__)~dbfb09.md) — Tells the delegate that a search was stopped.
