---
title: "init(elevationStyle:emphasisStyle:)"
path: /documentation/mapkit/mkstandardmapconfiguration/init(elevationstyle:emphasisstyle:)
url: https://developer.apple.com/documentation/mapkit/mkstandardmapconfiguration/init(elevationstyle:emphasisstyle:)
kind: init
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(elevationStyle:emphasisStyle:)

*Initializer*

Creates a standard map configuration with the specified elevation and emphasis styles.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
convenience init(elevationStyle: MKMapConfiguration.ElevationStyle, emphasisStyle: MKStandardMapConfiguration.EmphasisStyle)
```

## Parameters

- `elevationStyle`: One of the [`MKMapConfiguration.ElevationStyle`](../mkmapconfiguration/elevationstyle-swift.enum.md) modes.
- `emphasisStyle`: One of the [`MKStandardMapConfiguration.EmphasisStyle`](emphasisstyle-swift.enum.md) styles.

## See Also

### Creating a standard map configuration

- [`init()`](init().md) — Creates a new standard map configuration.
- [`init(elevationStyle:)`](init(elevationstyle_)~752126.md) — Creates a new standard map configuration with the specified elevation style.
- [`init(emphasisStyle:)`](init(emphasisstyle_)~58ff59.md) — Creates a standard map configuration with the specified emphasis style.
- [`MKMapConfiguration.ElevationStyle`](../mkmapconfiguration/elevationstyle-swift.enum.md) — Values that control the map’s elevation style.
- [`MKStandardMapConfiguration.EmphasisStyle`](emphasisstyle-swift.enum.md) — Values that control how the framework emphasizes map features.
