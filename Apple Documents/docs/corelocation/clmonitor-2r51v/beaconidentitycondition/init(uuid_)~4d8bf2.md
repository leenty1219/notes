---
title: "init(uuid:)"
path: /documentation/corelocation/clmonitor-2r51v/beaconidentitycondition/init(uuid:)
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/beaconidentitycondition/init(uuid:)
kind: init
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, macOS 14.0+"
---

# init(uuid:)

*Initializer*

Creates a beacon identity condition with the UUID characteristic only, and wildcard values for the major and minor characteristics.

**Availability:** iOS 17.0+, iPadOS 17.0+, macOS 14.0+

```swift
init(uuid: UUID)
```

## Parameters

- `uuid`: The [`NSUUID`](../../../foundation/nsuuid.md) that identifies the beacon.

## See Also

### Creating a beacon identity condition

- [`init(uuid:major:)`](init(uuid_major_)~31b3c9.md) — Creates a beacon identity condition with UUID and major characteristics, and a wildcard for the minor characteristic.
- [`init(uuid:major:minor:)`](init(uuid_major_minor_)~57d3de.md) — Creates a beacon identity condition with UUID, and major and minor characteristics.
