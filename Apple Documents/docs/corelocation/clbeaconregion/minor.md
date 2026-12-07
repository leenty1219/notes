---
title: "minor"
path: /documentation/corelocation/clbeaconregion/minor
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/minor
kind: property
module: Core Location
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# minor

*Instance Property*

The minor value from the beacon identity constraint that defines the beacon region.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
@NSCopying var minor: NSNumber? { get }
```

## Discussion

If you don’t specify a `minor` value for the beacon, the value of this property is `nil`. Operations that compare a beacon’s identity characteristics with the constraint’s characteristics ignore the `minor` value if this property is `nil`.

## See Also

### Getting the beacon identity

- [`uuid`](uuid.md) — The UUID value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`major`](major.md) — The major value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`beaconIdentityConstraint`](beaconidentityconstraint.md) — The beacon identity constraint that defines the beacon region. *(deprecated)*
