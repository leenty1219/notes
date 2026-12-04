---
title: "netService(_:didUpdateTXTRecord:)"
path: /documentation/foundation/netservicedelegate/netservice(_:didupdatetxtrecord:)
url: https://developer.apple.com/documentation/foundation/netservicedelegate/netservice(_:didupdatetxtrecord:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netService(_:didUpdateTXTRecord:)

*Instance Method*

Notifies the delegate that the TXT record for a given service has been updated.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netService(_ sender: NetService, didUpdateTXTRecord data: Data)
```

## Parameters

- `sender`: The service whose TXT record was updated.
- `data`: The new TXT record.

## See Also

### Related Documentation

- [`startMonitoring()`](../netservice/startmonitoring().md) — Starts the monitoring of TXT-record updates for the receiver. *(deprecated)*

### Using Network Services

- [`netServiceWillPublish(_:)`](netservicewillpublish(__)~701450.md) — Notifies the delegate that the network is ready to publish the service.
- [`netService(_:didNotPublish:)`](netservice(__didnotpublish_)~566198.md) — Notifies the delegate that a service could not be published.
- [`netServiceDidPublish(_:)`](netservicedidpublish(__)~fbe5e8.md) — Notifies the delegate that a service was successfully published.
- [`netServiceWillResolve(_:)`](netservicewillresolve(__)~4cc0b2.md) — Notifies the delegate that the network is ready to resolve the service.
- [`netService(_:didNotResolve:)`](netservice(__didnotresolve_)~20ceb9.md) — Informs the delegate that an error occurred during resolution of a given service.
- [`netServiceDidResolveAddress(_:)`](netservicedidresolveaddress(__)~0350cf.md) — Informs the delegate that the address for a given service was resolved.
- [`netServiceDidStop(_:)`](netservicedidstop(__)~09b5bd.md) — Informs the delegate that a [`publish()`](../netservice/publish().md) or [`resolve(withTimeout:)`](../netservice/resolve(withtimeout_)~c2a3ac.md) request was stopped.
