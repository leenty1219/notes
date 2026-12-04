---
title: "CTTelephonyNetworkInfo"
path: /documentation/coretelephony/cttelephonynetworkinfo
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo
kind: class
module: Core Telephony
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+"
---

# CTTelephonyNetworkInfo

*Class*

An object that provides notifications of changes to the user’s cellular service provider.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+

```swift
class CTTelephonyNetworkInfo
```

## Overview

Your app should be able to handle changes to the user’s cellular service provider. For example, the user could swap the device’s SIM card with one from another provider while your app is running.

This class also gives you access to the [`CTCarrier`](ctcarrier.md) object, which contains information about the user’s home cellular service provider.

## Topics

### Getting Information About the Cellular Service Provider

- [`dataServiceIdentifier`](cttelephonynetworkinfo/dataserviceidentifier.md) — The identifier of the service that’s currently providing data.
- [`delegate`](cttelephonynetworkinfo/delegate.md) — An object that the system notifies when the data service identifier changes.
- [`CTTelephonyNetworkInfoDelegate`](cttelephonynetworkinfodelegate.md) — The methods that the system invokes when data service changes occur.
- [`serviceCurrentRadioAccessTechnology`](cttelephonynetworkinfo/servicecurrentradioaccesstechnology.md) — A dictionary containing the current radio access technology registered to each service.
- [Radio Access Technology Constants](radio-access-technology-constants.md) — Constants that describe the current radio access technology.

### Deprecated

- [`currentRadioAccessTechnology`](cttelephonynetworkinfo/currentradioaccesstechnology.md) — The current radio access technology registered with the device. *(deprecated)*
- [`subscriberCellularProvider`](cttelephonynetworkinfo/subscribercellularprovider.md) — Information about the user’s cellular service provider. *(deprecated)*
- [`subscriberCellularProviderDidUpdateNotifier`](cttelephonynetworkinfo/subscribercellularproviderdidupdatenotifier.md) — A block dispatched when the user’s cellular service provider information changes. *(deprecated)*
- [`serviceSubscriberCellularProviders`](cttelephonynetworkinfo/servicesubscribercellularproviders.md) — A dictionary that contains carrier information about each service. *(deprecated)*
- [`serviceSubscriberCellularProvidersDidUpdateNotifier`](cttelephonynetworkinfo/servicesubscribercellularprovidersdidupdatenotifier.md) — A block dispatched when there are updates to the user’s cellular provider information for any service. *(deprecated)*
- [`CTRadioAccessTechnologyDidChange`](../foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange.md) — The name of the notification indicating that the radio access technology changed for one of the services. *(deprecated)*

### Structures

- [`CTTelephonyNetworkInfo.RadioAccessTechnologyDidChangeMessage`](cttelephonynetworkinfo/radioaccesstechnologydidchangemessage.md) — A message that posts when the radio access technology changes for one of the services.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Service information

- [iPhone quick switch](iphone-quick-switch.md) — Enable seamless app transition between multiple iPhones.
