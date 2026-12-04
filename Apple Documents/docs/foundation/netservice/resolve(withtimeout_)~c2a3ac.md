---
title: "resolve(withTimeout:)"
path: /documentation/foundation/netservice/resolve(withtimeout:)
url: https://developer.apple.com/documentation/foundation/netservice/resolve(withtimeout:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# resolve(withTimeout:)

*Instance Method*

Starts a resolve process of a finite duration for the service.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func resolve(withTimeout timeout: TimeInterval)
```

## Parameters

- `timeout`: The maximum number of seconds to attempt a resolve. A value of 0.0 indicates no timeout and a resolve process of indefinite duration.

## Discussion

During the resolve period, the service sends [`netServiceDidResolveAddress(_:)`](../netservicedelegate/netservicedidresolveaddress(__)~0350cf.md) to the delegate for each address it discovers that matches the service parameters. Once the timeout is hit, the service sends [`netServiceDidStop(_:)`](../netservicedelegate/netservicedidstop(__)~09b5bd.md) to the delegate. If no addresses resolve during the timeout period, the service sends [`netService(_:didNotResolve:)`](../netservicedelegate/netservice(__didnotresolve_)~20ceb9.md) to the delegate.

## See Also

### Related Documentation

- [`addresses`](addresses.md) — A read-only array containing `NSData` objects, each of which contains a socket address for the service. *(deprecated)*

### Using Network Services

- [`publish()`](publish().md) — Attempts to advertise the receiver’s on the network. *(deprecated)*
- [`publish(options:)`](publish(options_)~d21358.md) — Attempts to advertise the receiver on the network, with the given options. *(deprecated)*
- [`resolve()`](resolve().md) — Starts a resolve process for the service. *(deprecated)*
- [`port`](port.md) — The port on which the service is listening for connections. *(deprecated)*
- [`startMonitoring()`](startmonitoring().md) — Starts the monitoring of TXT-record updates for the receiver. *(deprecated)*
- [`stop()`](stop().md) — Halts a currently running attempt to publish or resolve a service. *(deprecated)*
- [`stopMonitoring()`](stopmonitoring().md) — Stops the monitoring of TXT-record updates for the receiver. *(deprecated)*
