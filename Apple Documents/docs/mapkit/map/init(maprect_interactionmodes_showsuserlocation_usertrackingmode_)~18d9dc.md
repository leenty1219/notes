---
title: "init(mapRect:interactionModes:showsUserLocation:userTrackingMode:)"
path: /documentation/mapkit/map/init(maprect:interactionmodes:showsuserlocation:usertrackingmode:)
url: https://developer.apple.com/documentation/mapkit/map/init(maprect:interactionmodes:showsuserlocation:usertrackingmode:)
kind: init
module: MapKit
platforms: "iOS 14.0+ (deprecated 17.0), iPadOS 14.0+ (deprecated 17.0), Mac Catalyst 14.0+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), tvOS 14.0+ (deprecated 17.0), visionOS, watchOS 7.0+ (deprecated 10.0)"
---

# init(mapRect:interactionModes:showsUserLocation:userTrackingMode:)

*Initializer*

Creates a map that displays a map rectangle and optionally configures available interactions, user location, and tracking behavior.

**Availability:** iOS 14.0+ (deprecated 17.0), iPadOS 14.0+ (deprecated 17.0), Mac Catalyst 14.0+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), tvOS 14.0+ (deprecated 17.0), visionOS, watchOS 7.0+ (deprecated 10.0)

```swift
@MainActor @preconcurrency init(mapRect: Binding<MKMapRect>, interactionModes: MapInteractionModes = .all, showsUserLocation: Bool = false, userTrackingMode: Binding<MapUserTrackingMode>? = nil) where Content == _DefaultMapContent
```

## Parameters

- `mapRect`: A binding to a rectangle on the map that corresponds to an area to display on the map.
- `interactionModes`: An enumeration that indicates the user interactions to which the map responds.
- `showsUserLocation`: A Boolean value that indicates the option to display a person’s location on a map. The map displays the location only if they authorized the app to access their location.
- `userTrackingMode`: A binding to a tracking mode that determines how the map responds to location updates.

## See Also

### Initializers

- [`init(coordinateRegion:interactionModes:showsUserLocation:userTrackingMode:)`](init(coordinateregion_interactionmodes_showsuserlocation_usertrackingmode_)~bdee40.md) — Creates a map that displays a coordinate region and optionally configures available interactions, user location, and tracking behavior. *(deprecated)*
- [`init(coordinateRegion:interactionModes:showsUserLocation:userTrackingMode:annotationItems:annotationContent:)`](init(coordinateregion_interactionmodes_showsuserlocation_usertrackingmode_annotationitems_annotationcontent_)~4478c5.md) — Creates a map that displays a coordinate region with annotations, and optionally configures available interactions, user location, and tracking behavior. *(deprecated)*
- [`init(mapRect:interactionModes:showsUserLocation:userTrackingMode:annotationItems:annotationContent:)`](init(maprect_interactionmodes_showsuserlocation_usertrackingmode_annotationitems_annotationcontent_)~0bab15.md) — Creates a map that displays a map rectangle with annotations, and optionally configures available interactions, user location, and tracking behavior. *(deprecated)*
