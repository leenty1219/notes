---
title: "carrierName"
path: /documentation/coretelephony/ctcarrier/carriername
url: https://developer.apple.com/documentation/coretelephony/ctcarrier/carriername
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)"
---

# carrierName

*Instance Property*

The name of the user’s home cellular service provider.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)

```swift
var carrierName: String? { get }
```

## Discussion

The carrier provides this string, formatting it for presentation to the user. The value does not change if the user is roaming; it always represents the provider with which the user has an account.

If you configure a device for a carrier and then remove the SIM card, this property retains the name of the carrier. If you then install a new SIM card, its carrier name replaces the previous value of this property.

The value for this property is `nil` if the user never configured a carrier for the device.

## See Also

### Getting Information About the Cellular Service Provider

- [`allowsVOIP`](allowsvoip.md) — Indicates if the carrier allows making VoIP calls on its network. *(deprecated)*
- [`isoCountryCode`](isocountrycode.md) — The ISO country code for the user’s cellular service provider. *(deprecated)*
- [`mobileCountryCode`](mobilecountrycode.md) — The mobile country code (MCC) for the user’s cellular service provider. *(deprecated)*
- [`mobileNetworkCode`](mobilenetworkcode.md) — The mobile network code for the user’s cellular service provider. *(deprecated)*
