---
title: "street"
path: /documentation/contacts/cnpostaladdress/street
url: https://developer.apple.com/documentation/contacts/cnpostaladdress/street
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# street

*Instance Property*

The street name in a postal address.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var street: String { get }
```

## Discussion

Multiline addresses are delimited by carriage returns (that is, “\n”).

## See Also

### Getting the Parts of a Postal Address

- [`city`](city.md) — The city name in a postal address.
- [`state`](state.md) — The state name in a postal address.
- [`postalCode`](postalcode.md) — The postal code in a postal address.
- [`country`](country.md) — The country or region name in a postal address.
- [`isoCountryCode`](isocountrycode.md) — The ISO country code for the country or region in a postal address, using the ISO 3166-1 alpha-2 standard.
- [`subAdministrativeArea`](subadministrativearea.md) — The subadministrative area (such as a county or other region) in a postal address.
- [`subLocality`](sublocality.md) — Additional information associated with the location, typically defined at the city or town level, in a postal address.
