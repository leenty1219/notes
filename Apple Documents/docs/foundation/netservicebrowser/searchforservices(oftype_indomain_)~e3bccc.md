---
title: "searchForServices(ofType:inDomain:)"
path: /documentation/foundation/netservicebrowser/searchforservices(oftype:indomain:)
url: https://developer.apple.com/documentation/foundation/netservicebrowser/searchforservices(oftype:indomain:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# searchForServices(ofType:inDomain:)

*Instance Method*

Starts a search for services of a particular type within a specific domain.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func searchForServices(ofType type: String, inDomain domainString: String)
```

## Parameters

- `type`: Type of the service to search for.
- `domainString`: Domain name in which to perform the search.

## Discussion

This method returns immediately, sending a [`netServiceBrowserWillSearch(_:)`](../netservicebrowserdelegate/netservicebrowserwillsearch(__)~2f0f0c.md) message to the delegate if the network was ready to initiate the search.The delegate receives subsequent [`netServiceBrowser(_:didFind:moreComing:)`](../netservicebrowserdelegate/netservicebrowser(__didfind_morecoming_)~4f5a0e.md) messages for each service discovered.

The `serviceType` argument must contain both the service type and transport layer information. To ensure that the mDNS responder searches for services, rather than hosts, make sure to prefix both the service name and transport layer name with an underscore character (”_”). For example, to search for an HTTP service on TCP, you would use the type string “`_http._tcp.`”. Note that the period character at the end is required.

The `domainName` argument can be an explicit domain name, the generic local domain `@"local."` (note trailing period, which indicates an absolute name), or the empty string (`@""`), which indicates the default registration domains. Usually, you pass in an empty string. Note that it is acceptable to use an empty string for the `domainName` argument when publishing or browsing a service, but do not rely on this for resolution.

## See Also

### Related Documentation

- [`netServiceBrowser(_:didFind:moreComing:)`](../netservicebrowserdelegate/netservicebrowser(__didfind_morecoming_)~4f5a0e.md) — Tells the delegate the sender found a service.
- [`netServiceBrowserWillSearch(_:)`](../netservicebrowserdelegate/netservicebrowserwillsearch(__)~2f0f0c.md) — Tells the delegate that a search is commencing.

### Using Network Service Browsers

- [`searchForBrowsableDomains()`](searchforbrowsabledomains().md) — Initiates a search for domains visible to the host. This method returns immediately. *(deprecated)*
- [`searchForRegistrationDomains()`](searchforregistrationdomains().md) — Initiates a search for domains in which the host may register services. *(deprecated)*
- [`stop()`](stop().md) — Halts a currently running search or resolution. *(deprecated)*
