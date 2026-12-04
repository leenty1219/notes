---
title: "CTRadioAccessTechnologyDidChangeNotification"
path: /documentation/coretelephony/ctradioaccesstechnologydidchangenotification
url: https://developer.apple.com/documentation/coretelephony/ctradioaccesstechnologydidchangenotification
kind: var
module: Core Telephony
platforms: "iOS 7.0+ (deprecated 12.0), iPadOS 7.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# CTRadioAccessTechnologyDidChangeNotification

*Global Variable*

The name of the notification indicating that the radio access technology changed for one of the services.

**Availability:** iOS 7.0+ (deprecated 12.0), iPadOS 7.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
extern NSString * const CTRadioAccessTechnologyDidChangeNotification;
```

## Discussion

The notification’s [`object`](../foundation/nsnotification/object.md) is an [`NSString`](../foundation/nsstring.md) that represents the service identifier of the service whose radio access technology has changed. Use this string as the key in [`serviceCurrentRadioAccessTechnology`](cttelephonynetworkinfo/servicecurrentradioaccesstechnology.md) to get the value of the new radio access technology for the service.

## See Also

### Deprecated

- [`currentRadioAccessTechnology`](cttelephonynetworkinfo/currentradioaccesstechnology.md) — The current radio access technology registered with the device. *(deprecated)*
- [`subscriberCellularProvider`](cttelephonynetworkinfo/subscribercellularprovider.md) — Information about the user’s cellular service provider. *(deprecated)*
- [`subscriberCellularProviderDidUpdateNotifier`](cttelephonynetworkinfo/subscribercellularproviderdidupdatenotifier.md) — A block dispatched when the user’s cellular service provider information changes. *(deprecated)*
- [`serviceSubscriberCellularProviders`](cttelephonynetworkinfo/servicesubscribercellularproviders.md) — A dictionary that contains carrier information about each service. *(deprecated)*
- [`serviceSubscriberCellularProvidersDidUpdateNotifier`](cttelephonynetworkinfo/servicesubscribercellularprovidersdidupdatenotifier.md) — A block dispatched when there are updates to the user’s cellular provider information for any service. *(deprecated)*
- [`CTServiceRadioAccessTechnologyDidChangeNotification`](ctserviceradioaccesstechnologydidchangenotification.md)
