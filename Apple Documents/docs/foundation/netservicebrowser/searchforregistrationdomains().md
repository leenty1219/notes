---
title: "searchForRegistrationDomains()"
path: /documentation/foundation/netservicebrowser/searchforregistrationdomains()
url: https://developer.apple.com/documentation/foundation/netservicebrowser/searchforregistrationdomains()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# searchForRegistrationDomains()

*Instance Method*

Initiates a search for domains in which the host may register services.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func searchForRegistrationDomains()
```

## Discussion

This method returns immediately, sending a [`netServiceBrowserWillSearch(_:)`](../netservicebrowserdelegate/netservicebrowserwillsearch(__)~2f0f0c.md) message to the delegate if the network was ready to initiate the search. The delegate receives a subsequent [`netServiceBrowser(_:didFindDomain:moreComing:)`](../netservicebrowserdelegate/netservicebrowser(__didfinddomain_morecoming_)~2ed876.md) message for each domain discovered.

Most network service browser clients do not have to use this method—it is sufficient to publish a service with the empty string, which registers it in any available registration domains automatically.

## See Also

### Related Documentation

- [`netServiceBrowserWillSearch(_:)`](../netservicebrowserdelegate/netservicebrowserwillsearch(__)~2f0f0c.md) — Tells the delegate that a search is commencing.
- [`netServiceBrowser(_:didFindDomain:moreComing:)`](../netservicebrowserdelegate/netservicebrowser(__didfinddomain_morecoming_)~2ed876.md) — Tells the delegate the sender found a domain.

### Using Network Service Browsers

- [`searchForBrowsableDomains()`](searchforbrowsabledomains().md) — Initiates a search for domains visible to the host. This method returns immediately. *(deprecated)*
- [`searchForServices(ofType:inDomain:)`](searchforservices(oftype_indomain_)~e3bccc.md) — Starts a search for services of a particular type within a specific domain. *(deprecated)*
- [`stop()`](stop().md) — Halts a currently running search or resolution. *(deprecated)*
