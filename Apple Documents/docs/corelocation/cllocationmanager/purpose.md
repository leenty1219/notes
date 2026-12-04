---
title: "purpose"
path: /documentation/corelocation/cllocationmanager/purpose
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/purpose
kind: property
module: Core Location
platforms: "macOS 10.7+ (deprecated 11.0)"
---

# purpose

*Instance Property*

An app-provided string that describes the reason for using location services.

**Availability:** macOS 10.7+ (deprecated 11.0)

```swift
var purpose: String? { get set }
```

## Discussion

If this property isn’t `nil` and the system needs to ask for the user’s consent to use location services, it displays the provided string. You can use this string to explain why your app is using location services.

You must set the value of this property prior to starting any location services. Because the string is ultimately displayed to the user, you should always load it from a localized strings file.

## See Also

### Properties

- [`headingAvailable`](headingavailable-swift.property.md) — A Boolean value indicating whether the location manager is able to generate heading-related events. *(deprecated)*
- [`locationServicesEnabled`](locationservicesenabled-swift.property.md) — A Boolean value indicating whether location services are enabled on the device. *(deprecated)*
- [`rangedRegions`](rangedregions.md) — The set of regions currently being tracked using ranging. *(deprecated)*
