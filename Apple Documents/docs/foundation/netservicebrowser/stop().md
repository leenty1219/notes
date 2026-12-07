---
title: "stop()"
path: /documentation/foundation/netservicebrowser/stop()
url: https://developer.apple.com/documentation/foundation/netservicebrowser/stop()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# stop()

*Instance Method*

Halts a currently running search or resolution.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func stop()
```

## Discussion

This method sends a [`netServiceBrowserDidStopSearch(_:)`](../netservicebrowserdelegate/netservicebrowserdidstopsearch(__)~dbfb09.md) message to the delegate and causes the browser to discard any pending search results.

## See Also

### Related Documentation

- [`netServiceBrowserDidStopSearch(_:)`](../netservicebrowserdelegate/netservicebrowserdidstopsearch(__)~dbfb09.md) — Tells the delegate that a search was stopped.

### Using Network Service Browsers

- [`searchForBrowsableDomains()`](searchforbrowsabledomains().md) — Initiates a search for domains visible to the host. This method returns immediately. *(deprecated)*
- [`searchForRegistrationDomains()`](searchforregistrationdomains().md) — Initiates a search for domains in which the host may register services. *(deprecated)*
- [`searchForServices(ofType:inDomain:)`](searchforservices(oftype_indomain_)~e3bccc.md) — Starts a search for services of a particular type within a specific domain. *(deprecated)*
