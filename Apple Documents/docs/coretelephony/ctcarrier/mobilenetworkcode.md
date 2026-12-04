---
title: "mobileNetworkCode"
path: /documentation/coretelephony/ctcarrier/mobilenetworkcode
url: https://developer.apple.com/documentation/coretelephony/ctcarrier/mobilenetworkcode
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)"
---

# mobileNetworkCode

*Instance Property*

The mobile network code for the user’s cellular service provider.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)

```swift
var mobileNetworkCode: String? { get }
```

## Discussion

A read-only [`NSString`](../../foundation/nsstring.md) object that represents the numeric mobile network code (MNC) for the user’s cellular service provider. Typing this property as an [`NSString`](../../foundation/nsstring.md) object, rather than a number type, preserves leading zeroes in MNCs.

The value for this property is `nil` if any of the following apply:

- There is no SIM card in the device.
- The device is outside of cellular service range.

The value may be `nil` on hardware prior to iPhone 4S when in airplane mode.

## See Also

### Getting Information About the Cellular Service Provider

- [`allowsVOIP`](allowsvoip.md) — Indicates if the carrier allows making VoIP calls on its network. *(deprecated)*
- [`carrierName`](carriername.md) — The name of the user’s home cellular service provider. *(deprecated)*
- [`isoCountryCode`](isocountrycode.md) — The ISO country code for the user’s cellular service provider. *(deprecated)*
- [`mobileCountryCode`](mobilecountrycode.md) — The mobile country code (MCC) for the user’s cellular service provider. *(deprecated)*
