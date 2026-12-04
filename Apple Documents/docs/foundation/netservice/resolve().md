---
title: "resolve()"
path: /documentation/foundation/netservice/resolve()
url: https://developer.apple.com/documentation/foundation/netservice/resolve()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)"
---

# resolve()

*Instance Method*

Starts a resolve process for the service.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)

```swift
func resolve()
```

## Discussion

Attempts to determine at least one address for the service. This method returns immediately, with success or failure indicated by the callbacks to the delegate.

In OS X v10.4, this method calls [`resolve(withTimeout:)`](resolve(withtimeout_)~c2a3ac.md) with a timeout value of `5`.

## See Also

### Related Documentation

- [`addresses`](addresses.md) — A read-only array containing `NSData` objects, each of which contains a socket address for the service. *(deprecated)*

### Using Network Services

- [`publish()`](publish().md) — Attempts to advertise the receiver’s on the network. *(deprecated)*
- [`publish(options:)`](publish(options_)~d21358.md) — Attempts to advertise the receiver on the network, with the given options. *(deprecated)*
- [`resolve(withTimeout:)`](resolve(withtimeout_)~c2a3ac.md) — Starts a resolve process of a finite duration for the service. *(deprecated)*
- [`port`](port.md) — The port on which the service is listening for connections. *(deprecated)*
- [`startMonitoring()`](startmonitoring().md) — Starts the monitoring of TXT-record updates for the receiver. *(deprecated)*
- [`stop()`](stop().md) — Halts a currently running attempt to publish or resolve a service. *(deprecated)*
- [`stopMonitoring()`](stopmonitoring().md) — Stops the monitoring of TXT-record updates for the receiver. *(deprecated)*
