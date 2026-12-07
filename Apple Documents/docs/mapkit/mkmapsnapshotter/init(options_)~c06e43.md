---
title: "init(options:)"
path: /documentation/mapkit/mkmapsnapshotter/init(options:)
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/init(options:)
kind: init
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(options:)

*Initializer*

Creates and returns a snapshotter object based on the specified options.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
init(options: MKMapSnapshotter.Options)
```

## Parameters

- `options`: The options to use when capturing the map imagery. See [`MKMapSnapshotter.Options`](options.md). This parameter may not be `nil`.

## Return Value

An initialized snapshotter object.

## See Also

### Creating a snapshotter object

- [`MKMapSnapshotter.Options`](options.md) — The options the snapshotter initializer uses to create a snapshotter to capture map-based imagery.
