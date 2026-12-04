---
title: "serviceSubscriberCellularProvidersDidUpdateNotifier"
path: /documentation/coretelephony/cttelephonynetworkinfo/servicesubscribercellularprovidersdidupdatenotifier
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo/servicesubscribercellularprovidersdidupdatenotifier
kind: property
module: Core Telephony
platforms: "iOS 12.0+ (deprecated 16.0), iPadOS 12.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)"
---

# serviceSubscriberCellularProvidersDidUpdateNotifier

*Instance Property*

A block dispatched when there are updates to the user’s cellular provider information for any service.

**Availability:** iOS 12.0+ (deprecated 16.0), iPadOS 12.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)

```swift
var serviceSubscriberCellularProvidersDidUpdateNotifier: ((String) -> Void)? { get set }
```

## Discussion

The block object executes on the default priority global dispatch queue when the user’s cellular provider information changes. This occurs, for example, if a user swaps the device’s SIM card with one from another provider, while your app is running.

To handle changes in cellular service provider information, define a block in your app and assign it to this property. Implement the block to support being called from any context. To get the new information, use the [`NSString`](../../foundation/nsstring.md) (which contains the identifier of the service whose information has changed) as the key into [`serviceSubscriberCellularProviders`](servicesubscribercellularproviders.md).

## See Also

### Deprecated

- [`currentRadioAccessTechnology`](currentradioaccesstechnology.md) — The current radio access technology registered with the device. *(deprecated)*
- [`subscriberCellularProvider`](subscribercellularprovider.md) — Information about the user’s cellular service provider. *(deprecated)*
- [`subscriberCellularProviderDidUpdateNotifier`](subscribercellularproviderdidupdatenotifier.md) — A block dispatched when the user’s cellular service provider information changes. *(deprecated)*
- [`serviceSubscriberCellularProviders`](servicesubscribercellularproviders.md) — A dictionary that contains carrier information about each service. *(deprecated)*
- [`CTRadioAccessTechnologyDidChange`](../../foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange.md) — The name of the notification indicating that the radio access technology changed for one of the services. *(deprecated)*
