---
title: "init(_:coordinate:)"
path: /documentation/mapkit/marker/init(_:coordinate:)-3bjj6
url: https://developer.apple.com/documentation/mapkit/marker/init(_:coordinate:)-3bjj6
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(_:coordinate:)

*Initializer*

Creates a marker at the given location.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(_ titleResource: LocalizedStringResource, coordinate: CLLocationCoordinate2D) where Label == Text
```

## Parameters

- `titleResource`: The localized string for the title.
- `coordinate`: The coordinate to display the marker at.
