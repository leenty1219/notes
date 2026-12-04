---
title: "isoCountryCode"
path: /documentation/coretelephony/ctcarrier/isocountrycode
url: https://developer.apple.com/documentation/coretelephony/ctcarrier/isocountrycode
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)"
---

# isoCountryCode

*Instance Property*

The ISO country code for the user’s cellular service provider.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)

```swift
var isoCountryCode: String? { get }
```

## Discussion

This property uses the ISO 3166-1 country code representation.

The value for this property is `nil` if any of the following apply:

- The device is in airplane mode.
- There is no SIM card in the device.
- The device is outside of cellular service range.

## See Also

### Getting Information About the Cellular Service Provider

- [`allowsVOIP`](allowsvoip.md) — Indicates if the carrier allows making VoIP calls on its network. *(deprecated)*
- [`carrierName`](carriername.md) — The name of the user’s home cellular service provider. *(deprecated)*
- [`mobileCountryCode`](mobilecountrycode.md) — The mobile country code (MCC) for the user’s cellular service provider. *(deprecated)*
- [`mobileNetworkCode`](mobilenetworkcode.md) — The mobile network code for the user’s cellular service provider. *(deprecated)*
