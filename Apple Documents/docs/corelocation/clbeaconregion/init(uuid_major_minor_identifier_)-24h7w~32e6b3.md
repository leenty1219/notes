---
title: "init(uuid:major:minor:identifier:)"
path: /documentation/corelocation/clbeaconregion/init(uuid:major:minor:identifier:)-24h7w
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/init(uuid:major:minor:identifier:)-24h7w
kind: init
module: Core Location
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# init(uuid:major:minor:identifier:)

*Initializer*

Creates and returns a region object that targets beacons with the specified UUID, and major and minor values.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
init(uuid: UUID, major: CLBeaconMajorValue, minor: CLBeaconMinorValue, identifier: String)
```

## Parameters

- `uuid`: A [`NSUUID`](../../foundation/nsuuid.md) that identifies the beacons to target.
- `major`: The [`CLBeaconMajorValue`](../clbeaconmajorvalue.md) that characterizes beacons for this region to target.
- `minor`: The [`CLBeaconMinorValue`](../clbeaconminorvalue.md) that characterizes beacons for this region to target.
- `identifier`: A unique identifier to associate with the returned region object. You use this identifier to differentiate regions within your app. This value can’t be `nil.`

## See Also

### Creating a beacon region

- [`init(beaconIdentityConstraint:identifier:)`](init(beaconidentityconstraint_identifier_)~6c9516.md) — Creates and returns a region object that targets beacons that satisfy the specified beacon identity constraints. *(deprecated)*
- [`init(uuid:identifier:)`](init(uuid_identifier_)-6hg8v~e305a7.md) — Creates and returns a region object that targets beacons with the specified UUID. *(deprecated)*
- [`init(uuid:major:identifier:)`](init(uuid_major_identifier_)-8ur0j~326fdb.md) — Creates and returns a region object that targets beacons with the specified UUID and major value. *(deprecated)*
- [`CLBeaconMajorValue`](../clbeaconmajorvalue.md) — The most significant value in a beacon.
- [`CLBeaconMinorValue`](../clbeaconminorvalue.md) — The least significant value in a beacon.
