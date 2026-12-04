---
title: "subscriberCellularProviderDidUpdateNotifier"
path: /documentation/coretelephony/cttelephonynetworkinfo/subscribercellularproviderdidupdatenotifier
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo/subscribercellularproviderdidupdatenotifier
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 12.0), iPadOS 4.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# subscriberCellularProviderDidUpdateNotifier

*Instance Property*

A block dispatched when the user’s cellular service provider information changes.

**Availability:** iOS 4.0+ (deprecated 12.0), iPadOS 4.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var subscriberCellularProviderDidUpdateNotifier: ((CTCarrier) -> Void)? { get set }
```

## Discussion

This block executes on the default priority global dispatch queue when the user’s cellular provider information changes. This occurs, for example, if a user swaps the device’s SIM card with one from another provider, while your app is running.

To handle changes in cellular service provider information, define a block in your app and assign it to this property. Implement the block to support being called from any context.

## See Also

### Deprecated

- [`currentRadioAccessTechnology`](currentradioaccesstechnology.md) — The current radio access technology registered with the device. *(deprecated)*
- [`subscriberCellularProvider`](subscribercellularprovider.md) — Information about the user’s cellular service provider. *(deprecated)*
- [`serviceSubscriberCellularProviders`](servicesubscribercellularproviders.md) — A dictionary that contains carrier information about each service. *(deprecated)*
- [`serviceSubscriberCellularProvidersDidUpdateNotifier`](servicesubscribercellularprovidersdidupdatenotifier.md) — A block dispatched when there are updates to the user’s cellular provider information for any service. *(deprecated)*
- [`CTRadioAccessTechnologyDidChange`](../../foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange.md) — The name of the notification indicating that the radio access technology changed for one of the services. *(deprecated)*
