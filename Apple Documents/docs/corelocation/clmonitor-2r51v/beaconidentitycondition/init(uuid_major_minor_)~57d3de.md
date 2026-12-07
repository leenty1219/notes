---
title: "init(uuid:major:minor:)"
path: /documentation/corelocation/clmonitor-2r51v/beaconidentitycondition/init(uuid:major:minor:)
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/beaconidentitycondition/init(uuid:major:minor:)
kind: init
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, macOS 14.0+"
---

# init(uuid:major:minor:)

*Initializer*

Creates a beacon identity condition with UUID, and major and minor characteristics.

**Availability:** iOS 17.0+, iPadOS 17.0+, macOS 14.0+

```swift
init(uuid: UUID, major: UInt16, minor: UInt16)
```

## Parameters

- `uuid`: The [`NSUUID`](../../../foundation/nsuuid.md) that identifies the beacon.
- `major`: The [`CLBeaconMajorValue`](../../clbeaconmajorvalue.md) that represents the beacon’s major value.
- `minor`: The [`CLBeaconMinorValue`](../../clbeaconminorvalue.md) that represents the beacon’s minor value.

## See Also

### Creating a beacon identity condition

- [`init(uuid:)`](init(uuid_)~4d8bf2.md) — Creates a beacon identity condition with the UUID characteristic only, and wildcard values for the major and minor characteristics.
- [`init(uuid:major:)`](init(uuid_major_)~31b3c9.md) — Creates a beacon identity condition with UUID and major characteristics, and a wildcard for the minor characteristic.
