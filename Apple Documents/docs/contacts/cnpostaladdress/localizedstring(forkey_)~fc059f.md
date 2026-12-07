---
title: "localizedString(forKey:)"
path: /documentation/contacts/cnpostaladdress/localizedstring(forkey:)
url: https://developer.apple.com/documentation/contacts/cnpostaladdress/localizedstring(forkey:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forKey:)

*Type Method*

Returns the localized name for the property associated with the specified key.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(forKey key: String) -> String
```

## Parameters

- `key`: The key for the property whose localized name is being returned.

## Return Value

The localized property name.

## See Also

### Getting Localized Postal Values

- [`CNPostalAddressStreetKey`](../cnpostaladdressstreetkey.md) — The street name of the address.
- [`CNPostalAddressCityKey`](../cnpostaladdresscitykey.md) — The city of the address.
- [`CNPostalAddressStateKey`](../cnpostaladdressstatekey.md) — The state name of the address.
- [`CNPostalAddressPostalCodeKey`](../cnpostaladdresspostalcodekey.md) — The postal code of the address.
- [`CNPostalAddressCountryKey`](../cnpostaladdresscountrykey.md) — The country or region name of the address.
- [`CNPostalAddressISOCountryCodeKey`](../cnpostaladdressisocountrycodekey.md) — The ISO country code of the address.
