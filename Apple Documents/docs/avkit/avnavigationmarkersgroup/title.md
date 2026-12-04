---
title: "title"
path: /documentation/avkit/avnavigationmarkersgroup/title
url: https://developer.apple.com/documentation/avkit/avnavigationmarkersgroup/title
kind: property
module: AVKit
platforms: "tvOS 9.0+"
---

# title

*Instance Property*

The title of the marker group.

**Availability:** tvOS 9.0+

```swift
var title: String? { get }
```

## Discussion

You set a marker group’s title with the [`AVNavigationMarkersGroup`](../avnavigationmarkersgroup.md) initializer. Each marker group in the [`navigationMarkerGroups`](../../avfoundation/avplayeritem/navigationmarkergroups.md) array of an [`AVPlayerItem`](../../avfoundation/avplayeritem.md) object must have a unique title. To use the marker group as a chapter list, set its title to `nil`.

## See Also

### Inspecting navigation metadata

- [`timedNavigationMarkers`](timednavigationmarkers.md) — The array of timed navigation markers for which the group provides navigation.
- [`dateRangeNavigationMarkers`](daterangenavigationmarkers.md) — The array of date range navigation markers for which the group provides navigation.
