---
title: "init(beaconIdentityConstraint:identifier:)"
path: /documentation/corelocation/clbeaconregion/init(beaconidentityconstraint:identifier:)
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/init(beaconidentityconstraint:identifier:)
kind: init
module: Core Location
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# init(beaconIdentityConstraint:identifier:)

*Initializer*

Creates and returns a region object that targets beacons that satisfy the specified beacon identity constraints.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
init(beaconIdentityConstraint: CLBeaconIdentityConstraint, identifier: String)
```

## Parameters

- `beaconIdentityConstraint`: A [`CLBeaconIdentityConstraint`](../clbeaconidentityconstraint.md) that describes the characteristics of beacons for the framework to target.
- `identifier`: A unique identifier to associate with the returned region object. You use this identifier to differentiate regions within your app. This value can’t be `nil`.

## See Also

### Creating a beacon region

- [`init(uuid:identifier:)`](init(uuid_identifier_)-6hg8v~e305a7.md) — Creates and returns a region object that targets beacons with the specified UUID. *(deprecated)*
- [`init(uuid:major:identifier:)`](init(uuid_major_identifier_)-8ur0j~326fdb.md) — Creates and returns a region object that targets beacons with the specified UUID and major value. *(deprecated)*
- [`init(uuid:major:minor:identifier:)`](init(uuid_major_minor_identifier_)-24h7w~32e6b3.md) — Creates and returns a region object that targets beacons with the specified UUID, and major and minor values. *(deprecated)*
- [`CLBeaconMajorValue`](../clbeaconmajorvalue.md) — The most significant value in a beacon.
- [`CLBeaconMinorValue`](../clbeaconminorvalue.md) — The least significant value in a beacon.
