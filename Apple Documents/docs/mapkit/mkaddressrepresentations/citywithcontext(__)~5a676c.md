---
title: "cityWithContext(_:)"
path: /documentation/mapkit/mkaddressrepresentations/citywithcontext(_:)
url: https://developer.apple.com/documentation/mapkit/mkaddressrepresentations/citywithcontext(_:)
kind: method
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# cityWithContext(_:)

*Instance Method*

The city name and, optionally and if applicable, state and region to provide additional disambiguating context.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func cityWithContext(_ style: MKAddressRepresentations.ContextStyle) -> String?
```

## Parameters

- `style`: The [`MKAddressRepresentations.ContextStyle`](contextstyle.md) to apply.

## See Also

### Getting a full address and city name

- [`fullAddress(includingRegion:singleLine:)`](fulladdress(includingregion_singleline_)~cf232c.md) — Returns the the location’s full address, optionally including the country or on a single link without line breaks.
