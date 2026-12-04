---
title: "CLBeaconMinorValue"
path: /documentation/corelocation/clbeaconminorvalue
url: https://developer.apple.com/documentation/corelocation/clbeaconminorvalue
kind: typealias
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLBeaconMinorValue

*Type Alias*

The least significant value in a beacon.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias CLBeaconMinorValue = UInt16
```

## See Also

### Creating a beacon region

- [`init(beaconIdentityConstraint:identifier:)`](clbeaconregion/init(beaconidentityconstraint_identifier_)~6c9516.md) — Creates and returns a region object that targets beacons that satisfy the specified beacon identity constraints. *(deprecated)*
- [`init(uuid:identifier:)`](clbeaconregion/init(uuid_identifier_)-6hg8v~e305a7.md) — Creates and returns a region object that targets beacons with the specified UUID. *(deprecated)*
- [`init(uuid:major:identifier:)`](clbeaconregion/init(uuid_major_identifier_)-8ur0j~326fdb.md) — Creates and returns a region object that targets beacons with the specified UUID and major value. *(deprecated)*
- [`init(uuid:major:minor:identifier:)`](clbeaconregion/init(uuid_major_minor_identifier_)-24h7w~32e6b3.md) — Creates and returns a region object that targets beacons with the specified UUID, and major and minor values. *(deprecated)*
- [`CLBeaconMajorValue`](clbeaconmajorvalue.md) — The most significant value in a beacon.
