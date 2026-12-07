---
title: "MKLaunchOptionsDirectionsModeKey"
path: /documentation/mapkit/mklaunchoptionsdirectionsmodekey
url: https://developer.apple.com/documentation/mapkit/mklaunchoptionsdirectionsmodekey
kind: var
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+"
---

# MKLaunchOptionsDirectionsModeKey

*Global Variable*

The mode of transportation.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+

```swift
let MKLaunchOptionsDirectionsModeKey: String
```

## Discussion

The value of this key is an [`NSString`](../foundation/nsstring.md) corresponding to one of the values described in [Directions mode values](directions-mode-values.md). You specify this key to tell the Maps app which mode of transport to use when generating directions.

## See Also

### Launch options

- [`MKLaunchOptionsCameraKey`](mklaunchoptionscamerakey.md) — The virtual camera to use for viewing the map.
- [`MKLaunchOptionsDirectionsModeCycling`](mklaunchoptionsdirectionsmodecycling.md) — Cycling directions between the specified start and end points.
- [`MKLaunchOptionsDirectionsModeDefault`](mklaunchoptionsdirectionsmodedefault.md) — Directions that match the user’s preferred transportation type.
- [`MKLaunchOptionsDirectionsModeDriving`](mklaunchoptionsdirectionsmodedriving.md) — Driving directions between the specified start and end points.
- [`MKLaunchOptionsDirectionsModeTransit`](mklaunchoptionsdirectionsmodetransit.md) — Public transit directions between the specified start and end points.
- [`MKLaunchOptionsDirectionsModeWalking`](mklaunchoptionsdirectionsmodewalking.md) — Walking directions between the specified start and end points.
- [`MKLaunchOptionsMapCenterKey`](mklaunchoptionsmapcenterkey.md) — The coordinate value on which to center the map.
- [`MKLaunchOptionsMapSpanKey`](mklaunchoptionsmapspankey.md) — The amount of the map to display.
- [`MKLaunchOptionsMapTypeKey`](mklaunchoptionsmaptypekey.md) — The type of map (standard, satellite, or hybrid) to display.
- [`MKLaunchOptionsShowsTrafficKey`](mklaunchoptionsshowstraffickey.md) — A Boolean value that indicates whether to display traffic information.
