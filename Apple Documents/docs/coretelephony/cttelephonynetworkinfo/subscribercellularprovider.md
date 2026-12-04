---
title: "subscriberCellularProvider"
path: /documentation/coretelephony/cttelephonynetworkinfo/subscribercellularprovider
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo/subscribercellularprovider
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 12.0), iPadOS 4.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# subscriberCellularProvider

*Instance Property*

Information about the user’s cellular service provider.

**Availability:** iOS 4.0+ (deprecated 12.0), iPadOS 4.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var subscriberCellularProvider: CTCarrier? { get }
```

## Discussion

A [`CTCarrier`](../ctcarrier.md) object that contains information about the user’s home cellular service provider. The home provider is the provider with whom the user has an account. This information is available immediately after you allocate and initialize the [`CTTelephonyNetworkInfo`](../cttelephonynetworkinfo.md) object.

## See Also

### Deprecated

- [`currentRadioAccessTechnology`](currentradioaccesstechnology.md) — The current radio access technology registered with the device. *(deprecated)*
- [`subscriberCellularProviderDidUpdateNotifier`](subscribercellularproviderdidupdatenotifier.md) — A block dispatched when the user’s cellular service provider information changes. *(deprecated)*
- [`serviceSubscriberCellularProviders`](servicesubscribercellularproviders.md) — A dictionary that contains carrier information about each service. *(deprecated)*
- [`serviceSubscriberCellularProvidersDidUpdateNotifier`](servicesubscribercellularprovidersdidupdatenotifier.md) — A block dispatched when there are updates to the user’s cellular provider information for any service. *(deprecated)*
- [`CTRadioAccessTechnologyDidChange`](../../foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange.md) — The name of the notification indicating that the radio access technology changed for one of the services. *(deprecated)*
