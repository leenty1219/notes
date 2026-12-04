---
title: "startMonitoring()"
path: /documentation/foundation/netservice/startmonitoring()
url: https://developer.apple.com/documentation/foundation/netservice/startmonitoring()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# startMonitoring()

*Instance Method*

Starts the monitoring of TXT-record updates for the receiver.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func startMonitoring()
```

## Discussion

The delegate must implement [`netService(_:didUpdateTXTRecord:)`](../netservicedelegate/netservice(__didupdatetxtrecord_)~9a22b7.md), which is called when the TXT record for the receiver is updated.

## See Also

### Using Network Services

- [`publish()`](publish().md) — Attempts to advertise the receiver’s on the network. *(deprecated)*
- [`publish(options:)`](publish(options_)~d21358.md) — Attempts to advertise the receiver on the network, with the given options. *(deprecated)*
- [`resolve()`](resolve().md) — Starts a resolve process for the service. *(deprecated)*
- [`resolve(withTimeout:)`](resolve(withtimeout_)~c2a3ac.md) — Starts a resolve process of a finite duration for the service. *(deprecated)*
- [`port`](port.md) — The port on which the service is listening for connections. *(deprecated)*
- [`stop()`](stop().md) — Halts a currently running attempt to publish or resolve a service. *(deprecated)*
- [`stopMonitoring()`](stopmonitoring().md) — Stops the monitoring of TXT-record updates for the receiver. *(deprecated)*
