---
title: "stop()"
path: /documentation/foundation/netservice/stop()
url: https://developer.apple.com/documentation/foundation/netservice/stop()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# stop()

*Instance Method*

Halts a currently running attempt to publish or resolve a service.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func stop()
```

## Discussion

The delegate will receive [`netServiceDidStop(_:)`](../netservicedelegate/netservicedidstop(__)~09b5bd.md) after the service stops.

It is safe to remove all strong references to the service immediately after calling [`stop()`](stop().md).

## See Also

### Using Network Services

- [`publish()`](publish().md) — Attempts to advertise the receiver’s on the network. *(deprecated)*
- [`publish(options:)`](publish(options_)~d21358.md) — Attempts to advertise the receiver on the network, with the given options. *(deprecated)*
- [`resolve()`](resolve().md) — Starts a resolve process for the service. *(deprecated)*
- [`resolve(withTimeout:)`](resolve(withtimeout_)~c2a3ac.md) — Starts a resolve process of a finite duration for the service. *(deprecated)*
- [`port`](port.md) — The port on which the service is listening for connections. *(deprecated)*
- [`startMonitoring()`](startmonitoring().md) — Starts the monitoring of TXT-record updates for the receiver. *(deprecated)*
- [`stopMonitoring()`](stopmonitoring().md) — Stops the monitoring of TXT-record updates for the receiver. *(deprecated)*
