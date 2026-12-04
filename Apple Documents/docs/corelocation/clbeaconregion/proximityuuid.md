---
title: "proximityUUID"
path: /documentation/corelocation/clbeaconregion/proximityuuid
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/proximityuuid
kind: property
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)"
---

# proximityUUID

*Instance Property*

The unique ID of the beacons you’re targeting.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)

```swift
var proximityUUID: UUID { get }
```

## Discussion

Typically, the UUID is unique to your company and is the same for all of the beacons that you install. Use the [`major`](major.md) and [`minor`](minor.md) values to differentiate the beacons in your installation.

## See Also

### Deprecated

- [`init(proximityUUID:identifier:)`](init(proximityuuid_identifier_)~acc61e.md) — Creates and returns a region object that targets a beacon with the specified UUID. *(deprecated)*
- [`init(proximityUUID:major:identifier:)`](init(proximityuuid_major_identifier_)~5d441f.md) — Creates and returns a region object that targets a beacon with the specified proximity ID and major value. *(deprecated)*
- [`init(proximityUUID:major:minor:identifier:)`](init(proximityuuid_major_minor_identifier_)~e8ce87.md) — Creates and returns a region object that targets a beacon with the specified proximity ID, major value, and minor value. *(deprecated)*
