---
title: "currentRadioAccessTechnology"
path: /documentation/coretelephony/cttelephonynetworkinfo/currentradioaccesstechnology
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo/currentradioaccesstechnology
kind: property
module: Core Telephony
platforms: "iOS 7.0+ (deprecated 12.0), iPadOS 7.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# currentRadioAccessTechnology

*Instance Property*

The current radio access technology registered with the device.

**Availability:** iOS 7.0+ (deprecated 12.0), iPadOS 7.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var currentRadioAccessTechnology: String? { get }
```

## Discussion

If the device isn’t registered on any network, this property is `nil`.

## See Also

### Deprecated

- [`subscriberCellularProvider`](subscribercellularprovider.md) — Information about the user’s cellular service provider. *(deprecated)*
- [`subscriberCellularProviderDidUpdateNotifier`](subscribercellularproviderdidupdatenotifier.md) — A block dispatched when the user’s cellular service provider information changes. *(deprecated)*
- [`serviceSubscriberCellularProviders`](servicesubscribercellularproviders.md) — A dictionary that contains carrier information about each service. *(deprecated)*
- [`serviceSubscriberCellularProvidersDidUpdateNotifier`](servicesubscribercellularprovidersdidupdatenotifier.md) — A block dispatched when there are updates to the user’s cellular provider information for any service. *(deprecated)*
- [`CTRadioAccessTechnologyDidChange`](../../foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange.md) — The name of the notification indicating that the radio access technology changed for one of the services. *(deprecated)*
