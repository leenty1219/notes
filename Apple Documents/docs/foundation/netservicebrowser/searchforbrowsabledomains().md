---
title: "searchForBrowsableDomains()"
path: /documentation/foundation/netservicebrowser/searchforbrowsabledomains()
url: https://developer.apple.com/documentation/foundation/netservicebrowser/searchforbrowsabledomains()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# searchForBrowsableDomains()

*Instance Method*

Initiates a search for domains visible to the host. This method returns immediately.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func searchForBrowsableDomains()
```

## Discussion

The delegate receives a [`netServiceBrowser(_:didFindDomain:moreComing:)`](../netservicebrowserdelegate/netservicebrowser(__didfinddomain_morecoming_)~2ed876.md) message for each domain discovered.

## See Also

### Using Network Service Browsers

- [`searchForRegistrationDomains()`](searchforregistrationdomains().md) — Initiates a search for domains in which the host may register services. *(deprecated)*
- [`searchForServices(ofType:inDomain:)`](searchforservices(oftype_indomain_)~e3bccc.md) — Starts a search for services of a particular type within a specific domain. *(deprecated)*
- [`stop()`](stop().md) — Halts a currently running search or resolution. *(deprecated)*
