---
title: "NetServiceBrowserDelegate"
path: /documentation/foundation/netservicebrowserdelegate
url: https://developer.apple.com/documentation/foundation/netservicebrowserdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# NetServiceBrowserDelegate

*Protocol*

The interface a net service browser uses to inform a delegate about the state of service discovery.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
protocol NetServiceBrowserDelegate : NSObjectProtocol
```

## Overview

Delegates of [`NetServiceBrowser`](netservicebrowser.md) instances optionally implement these methods.

## Topics

### Using Network Service Browsers

- [`netServiceBrowser(_:didFindDomain:moreComing:)`](netservicebrowserdelegate/netservicebrowser(__didfinddomain_morecoming_)~2ed876.md) — Tells the delegate the sender found a domain.
- [`netServiceBrowser(_:didRemoveDomain:moreComing:)`](netservicebrowserdelegate/netservicebrowser(__didremovedomain_morecoming_)~d67dd2.md) — Tells the delegate the a domain has disappeared or has become unavailable.
- [`netServiceBrowser(_:didFind:moreComing:)`](netservicebrowserdelegate/netservicebrowser(__didfind_morecoming_)~4f5a0e.md) — Tells the delegate the sender found a service.
- [`netServiceBrowser(_:didRemove:moreComing:)`](netservicebrowserdelegate/netservicebrowser(__didremove_morecoming_)~a7c880.md) — Tells the delegate a service has disappeared or has become unavailable.
- [`netServiceBrowserWillSearch(_:)`](netservicebrowserdelegate/netservicebrowserwillsearch(__)~2f0f0c.md) — Tells the delegate that a search is commencing.
- [`netServiceBrowser(_:didNotSearch:)`](netservicebrowserdelegate/netservicebrowser(__didnotsearch_)~fc693d.md) — Tells the delegate that a search was not successful.
- [`netServiceBrowserDidStopSearch(_:)`](netservicebrowserdelegate/netservicebrowserdidstopsearch(__)~dbfb09.md) — Tells the delegate that a search was stopped.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Service Discovery

- [`NetServiceBrowser`](netservicebrowser.md) — A network service browser that finds published services on a network using multicast DNS. *(deprecated)*
