---
title: "CTTelephonyNetworkInfoDelegate"
path: /documentation/coretelephony/cttelephonynetworkinfodelegate
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfodelegate
kind: protocol
module: Core Telephony
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# CTTelephonyNetworkInfoDelegate

*Protocol*

The methods that the system invokes when data service changes occur.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
protocol CTTelephonyNetworkInfoDelegate : NSObjectProtocol
```

## Topics

### Responding to Data Service Changes

- [`dataServiceIdentifierDidChange(_:)`](cttelephonynetworkinfodelegate/dataserviceidentifierdidchange(__)~62bb4b.md) — Informs the delegate when the identifier changes for the service that’s currently providing data.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Getting Information About the Cellular Service Provider

- [`dataServiceIdentifier`](cttelephonynetworkinfo/dataserviceidentifier.md) — The identifier of the service that’s currently providing data.
- [`delegate`](cttelephonynetworkinfo/delegate.md) — An object that the system notifies when the data service identifier changes.
- [`serviceCurrentRadioAccessTechnology`](cttelephonynetworkinfo/servicecurrentradioaccesstechnology.md) — A dictionary containing the current radio access technology registered to each service.
- [Radio Access Technology Constants](radio-access-technology-constants.md) — Constants that describe the current radio access technology.
