---
title: "publish(options:)"
path: /documentation/foundation/netservice/publish(options:)
url: https://developer.apple.com/documentation/foundation/netservice/publish(options:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# publish(options:)

*Instance Method*

Attempts to advertise the receiver on the network, with the given options.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func publish(options: NetService.Options = [])
```

## Parameters

- `options`: Options for the receiver. The supported options are described in [`NetService.Options`](options.md).

## Discussion

This method returns immediately, with success or failure indicated by the callbacks to the delegate.

## See Also

### Using Network Services

- [`publish()`](publish().md) — Attempts to advertise the receiver’s on the network. *(deprecated)*
- [`resolve()`](resolve().md) — Starts a resolve process for the service. *(deprecated)*
- [`resolve(withTimeout:)`](resolve(withtimeout_)~c2a3ac.md) — Starts a resolve process of a finite duration for the service. *(deprecated)*
- [`port`](port.md) — The port on which the service is listening for connections. *(deprecated)*
- [`startMonitoring()`](startmonitoring().md) — Starts the monitoring of TXT-record updates for the receiver. *(deprecated)*
- [`stop()`](stop().md) — Halts a currently running attempt to publish or resolve a service. *(deprecated)*
- [`stopMonitoring()`](stopmonitoring().md) — Stops the monitoring of TXT-record updates for the receiver. *(deprecated)*
