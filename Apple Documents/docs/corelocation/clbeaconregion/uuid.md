---
title: "uuid"
path: /documentation/corelocation/clbeaconregion/uuid
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/uuid
kind: property
module: Core Location
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# uuid

*Instance Property*

The UUID value from the beacon identity constraint that defines the beacon region.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
var uuid: UUID { get }
```

## Discussion

Typically, the UUID is unique to your company and is the same for all of the beacons that you install. Use the [`major`](major.md) and [`minor`](minor.md) values to differentiate the beacons in your installation.

## See Also

### Getting the beacon identity

- [`major`](major.md) — The major value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`minor`](minor.md) — The minor value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`beaconIdentityConstraint`](beaconidentityconstraint.md) — The beacon identity constraint that defines the beacon region. *(deprecated)*
