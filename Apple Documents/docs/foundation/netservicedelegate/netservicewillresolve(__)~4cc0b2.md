---
title: "netServiceWillResolve(_:)"
path: /documentation/foundation/netservicedelegate/netservicewillresolve(_:)
url: https://developer.apple.com/documentation/foundation/netservicedelegate/netservicewillresolve(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netServiceWillResolve(_:)

*Instance Method*

Notifies the delegate that the network is ready to resolve the service.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netServiceWillResolve(_ sender: NetService)
```

## Parameters

- `sender`: The service that the network is ready to resolve.

## Discussion

Resolution of the service proceeds asynchronously and may still generate a call to the delegate’s [`netService(_:didNotResolve:)`](netservice(__didnotresolve_)~20ceb9.md) method if an error occurs.

## See Also

### Using Network Services

- [`netServiceWillPublish(_:)`](netservicewillpublish(__)~701450.md) — Notifies the delegate that the network is ready to publish the service.
- [`netService(_:didNotPublish:)`](netservice(__didnotpublish_)~566198.md) — Notifies the delegate that a service could not be published.
- [`netServiceDidPublish(_:)`](netservicedidpublish(__)~fbe5e8.md) — Notifies the delegate that a service was successfully published.
- [`netService(_:didNotResolve:)`](netservice(__didnotresolve_)~20ceb9.md) — Informs the delegate that an error occurred during resolution of a given service.
- [`netServiceDidResolveAddress(_:)`](netservicedidresolveaddress(__)~0350cf.md) — Informs the delegate that the address for a given service was resolved.
- [`netService(_:didUpdateTXTRecord:)`](netservice(__didupdatetxtrecord_)~9a22b7.md) — Notifies the delegate that the TXT record for a given service has been updated.
- [`netServiceDidStop(_:)`](netservicedidstop(__)~09b5bd.md) — Informs the delegate that a [`publish()`](../netservice/publish().md) or [`resolve(withTimeout:)`](../netservice/resolve(withtimeout_)~c2a3ac.md) request was stopped.
