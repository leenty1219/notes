---
title: "init(_:monogram:coordinate:)"
path: /documentation/mapkit/marker/init(_:monogram:coordinate:)-77k4r
url: https://developer.apple.com/documentation/mapkit/marker/init(_:monogram:coordinate:)-77k4r
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(_:monogram:coordinate:)

*Initializer*

Creates a marker at the given location with a monogram displayed as the balloon’s icon.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(_ titleResource: LocalizedStringResource, monogram: Text, coordinate: CLLocationCoordinate2D) where Label == Label<Text, Text>
```

## Parameters

- `titleResource`: The localized string for the title.
- `monogram`: Up to three characters to display on the marker’s balloon.
- `coordinate`: The coordinate to display the marker at.
