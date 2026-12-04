---
title: "init(proximityUUID:major:minor:identifier:)"
path: /documentation/corelocation/clbeaconregion/init(proximityuuid:major:minor:identifier:)
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/init(proximityuuid:major:minor:identifier:)
kind: init
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)"
---

# init(proximityUUID:major:minor:identifier:)

*Initializer*

Creates and returns a region object that targets a beacon with the specified proximity ID, major value, and minor value.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)

```swift
init(proximityUUID: UUID, major: CLBeaconMajorValue, minor: CLBeaconMinorValue, identifier: String)
```

## Parameters

- `proximityUUID`: The proximity ID of the beacon you’re targeting. This value can’t be `nil`.
- `major`: The major value that you use to identify one or more beacons.
- `minor`: The minor value that you use to identify a specific beacon.
- `identifier`: A unique identifier to associate with the returned region object. You use this identifier to differentiate regions within your app. This value can’t be `nil`.

## Return Value

An initialized beacon region object.

## Discussion

This method creates a region that reports the beacon with the specified `proximityUUID`, `major`, and `minor` values.

## See Also

### Deprecated

- [`init(proximityUUID:identifier:)`](init(proximityuuid_identifier_)~acc61e.md) — Creates and returns a region object that targets a beacon with the specified UUID. *(deprecated)*
- [`init(proximityUUID:major:identifier:)`](init(proximityuuid_major_identifier_)~5d441f.md) — Creates and returns a region object that targets a beacon with the specified proximity ID and major value. *(deprecated)*
- [`proximityUUID`](proximityuuid.md) — The unique ID of the beacons you’re targeting. *(deprecated)*
