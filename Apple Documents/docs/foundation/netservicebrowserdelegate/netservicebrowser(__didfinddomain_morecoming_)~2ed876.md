---
title: "netServiceBrowser(_:didFindDomain:moreComing:)"
path: /documentation/foundation/netservicebrowserdelegate/netservicebrowser(_:didfinddomain:morecoming:)
url: https://developer.apple.com/documentation/foundation/netservicebrowserdelegate/netservicebrowser(_:didfinddomain:morecoming:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netServiceBrowser(_:didFindDomain:moreComing:)

*Instance Method*

Tells the delegate the sender found a domain.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netServiceBrowser(_ browser: NetServiceBrowser, didFindDomain domainString: String, moreComing: Bool)
```

## Parameters

- `browser`: Sender of this delegate message.
- `domainString`: Name of the domain found by `netServiceBrowser`.
- `moreComing`: [`true`](../../swift/true.md) when `netServiceBrowser` is waiting for additional domains. [`false`](../../swift/false.md) when there are no additional domains.

## Discussion

The delegate uses this message to compile a list of available domains. It should wait until `moreDomainsComing` is [`false`](../../swift/false.md) to do a bulk update of user interface elements.

## See Also

### Related Documentation

- [`searchForBrowsableDomains()`](../netservicebrowser/searchforbrowsabledomains().md) — Initiates a search for domains visible to the host. This method returns immediately. *(deprecated)*
- [Bonjour Overview](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NetServices/Introduction.html#//apple_ref/doc/uid/10000119i)
- [NSNetServices and CFNetServices Programming Guide](https://developer.apple.com/library/archive/documentation/Networking/Conceptual/NSNetServiceProgGuide/Introduction.html#//apple_ref/doc/uid/TP40002736)
- [`searchForRegistrationDomains()`](../netservicebrowser/searchforregistrationdomains().md) — Initiates a search for domains in which the host may register services. *(deprecated)*

### Using Network Service Browsers

- [`netServiceBrowser(_:didRemoveDomain:moreComing:)`](netservicebrowser(__didremovedomain_morecoming_)~d67dd2.md) — Tells the delegate the a domain has disappeared or has become unavailable.
- [`netServiceBrowser(_:didFind:moreComing:)`](netservicebrowser(__didfind_morecoming_)~4f5a0e.md) — Tells the delegate the sender found a service.
- [`netServiceBrowser(_:didRemove:moreComing:)`](netservicebrowser(__didremove_morecoming_)~a7c880.md) — Tells the delegate a service has disappeared or has become unavailable.
- [`netServiceBrowserWillSearch(_:)`](netservicebrowserwillsearch(__)~2f0f0c.md) — Tells the delegate that a search is commencing.
- [`netServiceBrowser(_:didNotSearch:)`](netservicebrowser(__didnotsearch_)~fc693d.md) — Tells the delegate that a search was not successful.
- [`netServiceBrowserDidStopSearch(_:)`](netservicebrowserdidstopsearch(__)~dbfb09.md) — Tells the delegate that a search was stopped.
