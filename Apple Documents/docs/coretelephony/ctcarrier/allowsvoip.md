---
title: "allowsVOIP"
path: /documentation/coretelephony/ctcarrier/allowsvoip
url: https://developer.apple.com/documentation/coretelephony/ctcarrier/allowsvoip
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)"
---

# allowsVOIP

*Instance Property*

Indicates if the carrier allows making VoIP calls on its network.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)

```swift
var allowsVOIP: Bool { get }
```

## Discussion

A read-only Boolean value that is [`true`](../../swift/true.md) if the carrier allows making VoIP calls on its network, or [`false`](../../swift/false.md) if not.

If you configure a device for a carrier and then remove the SIM card, this property retains the Boolean value indicating the carrier’s policy regarding VoIP. If you then install a new SIM card, its VoIP policy Boolean replaces the previous value of this property.

## See Also

### Getting Information About the Cellular Service Provider

- [`carrierName`](carriername.md) — The name of the user’s home cellular service provider. *(deprecated)*
- [`isoCountryCode`](isocountrycode.md) — The ISO country code for the user’s cellular service provider. *(deprecated)*
- [`mobileCountryCode`](mobilecountrycode.md) — The mobile country code (MCC) for the user’s cellular service provider. *(deprecated)*
- [`mobileNetworkCode`](mobilenetworkcode.md) — The mobile network code for the user’s cellular service provider. *(deprecated)*
