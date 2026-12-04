---
title: "NetServiceDelegate"
path: /documentation/foundation/netservicedelegate
url: https://developer.apple.com/documentation/foundation/netservicedelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# NetServiceDelegate

*Protocol*

The interface a net service uses to inform its delegate about the state of the service it offers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
protocol NetServiceDelegate : NSObjectProtocol
```

## Overview

The [`NetServiceDelegate`](netservicedelegate.md) protocol defines the optional methods implemented by delegates of [`NetService`](netservice.md) objects.

## Topics

### Using Network Services

- [`netServiceWillPublish(_:)`](netservicedelegate/netservicewillpublish(__)~701450.md) — Notifies the delegate that the network is ready to publish the service.
- [`netService(_:didNotPublish:)`](netservicedelegate/netservice(__didnotpublish_)~566198.md) — Notifies the delegate that a service could not be published.
- [`netServiceDidPublish(_:)`](netservicedelegate/netservicedidpublish(__)~fbe5e8.md) — Notifies the delegate that a service was successfully published.
- [`netServiceWillResolve(_:)`](netservicedelegate/netservicewillresolve(__)~4cc0b2.md) — Notifies the delegate that the network is ready to resolve the service.
- [`netService(_:didNotResolve:)`](netservicedelegate/netservice(__didnotresolve_)~20ceb9.md) — Informs the delegate that an error occurred during resolution of a given service.
- [`netServiceDidResolveAddress(_:)`](netservicedelegate/netservicedidresolveaddress(__)~0350cf.md) — Informs the delegate that the address for a given service was resolved.
- [`netService(_:didUpdateTXTRecord:)`](netservicedelegate/netservice(__didupdatetxtrecord_)~9a22b7.md) — Notifies the delegate that the TXT record for a given service has been updated.
- [`netServiceDidStop(_:)`](netservicedelegate/netservicedidstop(__)~09b5bd.md) — Informs the delegate that a [`publish()`](netservice/publish().md) or [`resolve(withTimeout:)`](netservice/resolve(withtimeout_)~c2a3ac.md) request was stopped.

### Accepting Connections

- [`netService(_:didAcceptConnectionWith:outputStream:)`](netservicedelegate/netservice(__didacceptconnectionwith_outputstream_)~c46d13.md) — Called when a client connects to a service managed by Bonjour.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Local Network Services

- [`NetService`](netservice.md) — A network service that broadcasts its availability using multicast DNS. *(deprecated)*
- [`NSBonjourServices`](../bundleresources/information-property-list/nsbonjourservices.md) — Bonjour service types browsed by the app.
- [`NSLocalNetworkUsageDescription`](../bundleresources/information-property-list/nslocalnetworkusagedescription.md) — A message that tells people why the app is requesting access to the local network.
