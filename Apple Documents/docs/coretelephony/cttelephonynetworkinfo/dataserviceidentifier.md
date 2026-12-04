---
title: "dataServiceIdentifier"
path: /documentation/coretelephony/cttelephonynetworkinfo/dataserviceidentifier
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfo/dataserviceidentifier
kind: property
module: Core Telephony
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# dataServiceIdentifier

*Instance Property*

The identifier of the service that’s currently providing data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var dataServiceIdentifier: String? { get }
```

## See Also

### Getting Information About the Cellular Service Provider

- [`delegate`](delegate.md) — An object that the system notifies when the data service identifier changes.
- [`CTTelephonyNetworkInfoDelegate`](../cttelephonynetworkinfodelegate.md) — The methods that the system invokes when data service changes occur.
- [`serviceCurrentRadioAccessTechnology`](servicecurrentradioaccesstechnology.md) — A dictionary containing the current radio access technology registered to each service.
- [Radio Access Technology Constants](../radio-access-technology-constants.md) — Constants that describe the current radio access technology.
