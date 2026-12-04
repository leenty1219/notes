---
title: "major"
path: /documentation/corelocation/clbeaconregion/major
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/major
kind: property
module: Core Location
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# major

*Instance Property*

The major value from the beacon identity constraint that defines the beacon region.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
@NSCopying var major: NSNumber? { get }
```

## Discussion

If you don’t specify a [`major`](../clbeaconidentityconstraint/major.md) value for the beacon, the value of this property is `nil`. Operations that compare a beacon’s identity characteristics with the constraint’s characteristics ignore the `major` value if this property is `nil`.

## See Also

### Getting the beacon identity

- [`uuid`](uuid.md) — The UUID value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`minor`](minor.md) — The minor value from the beacon identity constraint that defines the beacon region. *(deprecated)*
- [`beaconIdentityConstraint`](beaconidentityconstraint.md) — The beacon identity constraint that defines the beacon region. *(deprecated)*
