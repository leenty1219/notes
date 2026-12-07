---
title: "netService(_:didNotResolve:)"
path: /documentation/foundation/netservicedelegate/netservice(_:didnotresolve:)
url: https://developer.apple.com/documentation/foundation/netservicedelegate/netservice(_:didnotresolve:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# netService(_:didNotResolve:)

*Instance Method*

Informs the delegate that an error occurred during resolution of a given service.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
optional func netService(_ sender: NetService, didNotResolve errorDict: [String : NSNumber])
```

## Parameters

- `sender`: The service that did not resolve.
- `errorDict`: A dictionary containing information about the problem. The dictionary contains the keys [`errorCode`](../netservice/errorcode-swift.type.property.md) and [`errorDomain`](../netservice/errordomain.md).

## Discussion

Clients may try to resolve again upon receiving this error. For example, a DNS rotary may yield different IP addresses on different resolution requests. A common error condition is that no addresses were resolved during the timeout period specified in [`resolve(withTimeout:)`](../netservice/resolve(withtimeout_)~c2a3ac.md).

## See Also

### Using Network Services

- [`netServiceWillPublish(_:)`](netservicewillpublish(__)~701450.md) — Notifies the delegate that the network is ready to publish the service.
- [`netService(_:didNotPublish:)`](netservice(__didnotpublish_)~566198.md) — Notifies the delegate that a service could not be published.
- [`netServiceDidPublish(_:)`](netservicedidpublish(__)~fbe5e8.md) — Notifies the delegate that a service was successfully published.
- [`netServiceWillResolve(_:)`](netservicewillresolve(__)~4cc0b2.md) — Notifies the delegate that the network is ready to resolve the service.
- [`netServiceDidResolveAddress(_:)`](netservicedidresolveaddress(__)~0350cf.md) — Informs the delegate that the address for a given service was resolved.
- [`netService(_:didUpdateTXTRecord:)`](netservice(__didupdatetxtrecord_)~9a22b7.md) — Notifies the delegate that the TXT record for a given service has been updated.
- [`netServiceDidStop(_:)`](netservicedidstop(__)~09b5bd.md) — Informs the delegate that a [`publish()`](../netservice/publish().md) or [`resolve(withTimeout:)`](../netservice/resolve(withtimeout_)~c2a3ac.md) request was stopped.
