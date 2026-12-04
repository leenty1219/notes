---
title: "init(proximityUUID:major:identifier:)"
path: /documentation/corelocation/clbeaconregion/init(proximityuuid:major:identifier:)
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/init(proximityuuid:major:identifier:)
kind: init
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)"
---

# init(proximityUUID:major:identifier:)

*Initializer*

Creates and returns a region object that targets a beacon with the specified proximity ID and major value.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)

```swift
init(proximityUUID: UUID, major: CLBeaconMajorValue, identifier: String)
```

## Parameters

- `proximityUUID`: The unique ID of the beacons you’re targeting. This value can’t be `nil`.
- `major`: The major value that you use to identify one or more beacons.
- `identifier`: A unique identifier to associate with the returned region object. You use this identifier to differentiate regions within your app. This value can’t be `nil`.

## Return Value

An initialized beacon region object.

## Discussion

This method creates a region that reports all beacons with the specified `proximityUUID` and `major` values. The system ignores the beacon’s [`minor`](minor.md) value.

## See Also

### Deprecated

- [`init(proximityUUID:identifier:)`](init(proximityuuid_identifier_)~acc61e.md) — Creates and returns a region object that targets a beacon with the specified UUID. *(deprecated)*
- [`init(proximityUUID:major:minor:identifier:)`](init(proximityuuid_major_minor_identifier_)~e8ce87.md) — Creates and returns a region object that targets a beacon with the specified proximity ID, major value, and minor value. *(deprecated)*
- [`proximityUUID`](proximityuuid.md) — The unique ID of the beacons you’re targeting. *(deprecated)*
