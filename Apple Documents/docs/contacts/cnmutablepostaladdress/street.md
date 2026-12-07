---
title: "street"
path: /documentation/contacts/cnmutablepostaladdress/street
url: https://developer.apple.com/documentation/contacts/cnmutablepostaladdress/street
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# street

*Instance Property*

The street name of the address.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var street: String { get set }
```

## Discussion

A multiline address is delimited with carriage returns (that is, `n`).

## See Also

### Modifying the Parts of a Postal Address

- [`city`](city.md) — The city name of the address.
- [`state`](state.md) — The state name of the address.
- [`postalCode`](postalcode.md) — The postal code of the address.
- [`country`](country.md) — The country or region name of the address.
- [`isoCountryCode`](isocountrycode.md) — The ISO country code, using the ISO 3166-1 alpha-2 standard.
- [`subAdministrativeArea`](subadministrativearea.md) — The subadministrative area (such as a county or other region) in a postal address.
- [`subLocality`](sublocality.md) — Additional information associated with the location, typically defined at the city or town level, in a postal address.
