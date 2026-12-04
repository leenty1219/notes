---
title: "init(elevationStyle:)"
path: /documentation/mapkit/mkstandardmapconfiguration/init(elevationstyle:)
url: https://developer.apple.com/documentation/mapkit/mkstandardmapconfiguration/init(elevationstyle:)
kind: init
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(elevationStyle:)

*Initializer*

Creates a new standard map configuration with the specified elevation style.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
convenience init(elevationStyle: MKMapConfiguration.ElevationStyle)
```

## Parameters

- `elevationStyle`: One of the [`MKMapConfiguration.ElevationStyle`](../mkmapconfiguration/elevationstyle-swift.enum.md) modes.

## See Also

### Creating a standard map configuration

- [`init()`](init().md) — Creates a new standard map configuration.
- [`init(elevationStyle:emphasisStyle:)`](init(elevationstyle_emphasisstyle_)~aa3f16.md) — Creates a standard map configuration with the specified elevation and emphasis styles.
- [`init(emphasisStyle:)`](init(emphasisstyle_)~58ff59.md) — Creates a standard map configuration with the specified emphasis style.
- [`MKMapConfiguration.ElevationStyle`](../mkmapconfiguration/elevationstyle-swift.enum.md) — Values that control the map’s elevation style.
- [`MKStandardMapConfiguration.EmphasisStyle`](emphasisstyle-swift.enum.md) — Values that control how the framework emphasizes map features.
