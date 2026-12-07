---
title: "locationServicesEnabled"
path: /documentation/corelocation/cllocationmanager/locationservicesenabled-swift.property
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/locationservicesenabled-swift.property
kind: property
module: Core Location
platforms: "macOS 10.15+ (deprecated 10.15)"
---

# locationServicesEnabled

*Instance Property*

A Boolean value indicating whether location services are enabled on the device.

**Availability:** macOS 10.15+ (deprecated 10.15)

```swift
var locationServicesEnabled: Bool { get }
```

## Discussion

In iOS, the user can enable or disable location services using the controls in Settings > Location Services. In macOS, the user can enable or disable location services from the Security & Privacy system preference.

If this property contains the value [`false`](../../swift/false.md) and you start location updates anyway, the Core Location framework prompts the user with a confirmation alert asking whether location services should be reenabled.

### Special Considerations

In iOS, this property is declared as `nonatomic`. In macOS, it is declared as `atomic`.

## See Also

### Properties

- [`headingAvailable`](headingavailable-swift.property.md) — A Boolean value indicating whether the location manager is able to generate heading-related events. *(deprecated)*
- [`purpose`](purpose.md) — An app-provided string that describes the reason for using location services. *(deprecated)*
- [`rangedRegions`](rangedregions.md) — The set of regions currently being tracked using ranging. *(deprecated)*
