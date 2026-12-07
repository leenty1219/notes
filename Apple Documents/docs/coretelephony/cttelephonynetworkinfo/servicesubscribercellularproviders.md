---
title: "serviceSubscriberCellularProviders"
path: /documentation/coretelephony/cttelephonynetworkinfo/servicesubscribercellularproviders
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo/servicesubscribercellularproviders
kind: property
module: Core Telephony
platforms: "iOS 12.0+ (deprecated 16.0), iPadOS 12.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)"
---

# serviceSubscriberCellularProviders

*Instance Property*

A dictionary that contains carrier information about each service.

**Availability:** iOS 12.0+ (deprecated 16.0), iPadOS 12.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)

```swift
var serviceSubscriberCellularProviders: [String : CTCarrier]? { get }
```

## Discussion

The keys for the [`serviceSubscriberCellularProviders`](servicesubscribercellularproviders.md) dictionary are [`NSString`](../../foundation/nsstring.md) objects, each of which represents a service. Each entry in the dictionary is a [`CTCarrier`](../ctcarrier.md) object, which contains information about the subscriber’s home cellular service provider.

> **Note**
>
>  In this context, the “home” provider is the one with which the user has a cellular plan, as opposed to a roaming provider.

Although the actual value of a key isn’t important, you can also use it to get the current radio access technology associated with the service. To do so, pass the key to the [`serviceCurrentRadioAccessTechnology`](servicecurrentradioaccesstechnology.md) dictionary.

## See Also

### Deprecated

- [`currentRadioAccessTechnology`](currentradioaccesstechnology.md) — The current radio access technology registered with the device. *(deprecated)*
- [`subscriberCellularProvider`](subscribercellularprovider.md) — Information about the user’s cellular service provider. *(deprecated)*
- [`subscriberCellularProviderDidUpdateNotifier`](subscribercellularproviderdidupdatenotifier.md) — A block dispatched when the user’s cellular service provider information changes. *(deprecated)*
- [`serviceSubscriberCellularProvidersDidUpdateNotifier`](servicesubscribercellularprovidersdidupdatenotifier.md) — A block dispatched when there are updates to the user’s cellular provider information for any service. *(deprecated)*
- [`CTRadioAccessTechnologyDidChange`](../../foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange.md) — The name of the notification indicating that the radio access technology changed for one of the services. *(deprecated)*
