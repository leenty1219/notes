---
title: "netServiceDidResolveAddress(_:)"
path: /documentation/foundation/netservicedelegate/netservicedidresolveaddress(_:)
url: https://developer.apple.com/documentation/foundation/netservicedelegate/netservicedidresolveaddress(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netServiceDidResolveAddress(_:)

*Instance Method*

Informs the delegate that the address for a given service was resolved.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netServiceDidResolveAddress(_ sender: NetService)
```

## Parameters

- `sender`: The service that was resolved.

## Discussion

The delegate can use the [`addresses`](../netservice/addresses.md) method to retrieve the service’s address. If the delegate needs only one address, it can stop the resolution process using [`stop()`](../netservice/stop().md). Otherwise, the resolution will continue until the timeout specified in [`resolve(withTimeout:)`](../netservice/resolve(withtimeout_)~c2a3ac.md) is reached.

## See Also

### Related Documentation

- [`addresses`](../netservice/addresses.md) — A read-only array containing `NSData` objects, each of which contains a socket address for the service. *(deprecated)*

### Using Network Services

- [`netServiceWillPublish(_:)`](netservicewillpublish(__)~701450.md) — Notifies the delegate that the network is ready to publish the service.
- [`netService(_:didNotPublish:)`](netservice(__didnotpublish_)~566198.md) — Notifies the delegate that a service could not be published.
- [`netServiceDidPublish(_:)`](netservicedidpublish(__)~fbe5e8.md) — Notifies the delegate that a service was successfully published.
- [`netServiceWillResolve(_:)`](netservicewillresolve(__)~4cc0b2.md) — Notifies the delegate that the network is ready to resolve the service.
- [`netService(_:didNotResolve:)`](netservice(__didnotresolve_)~20ceb9.md) — Informs the delegate that an error occurred during resolution of a given service.
- [`netService(_:didUpdateTXTRecord:)`](netservice(__didupdatetxtrecord_)~9a22b7.md) — Notifies the delegate that the TXT record for a given service has been updated.
- [`netServiceDidStop(_:)`](netservicedidstop(__)~09b5bd.md) — Informs the delegate that a [`publish()`](../netservice/publish().md) or [`resolve(withTimeout:)`](../netservice/resolve(withtimeout_)~c2a3ac.md) request was stopped.
