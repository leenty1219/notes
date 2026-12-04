---
title: "init(title:timedNavigationMarkers:)"
path: /documentation/avkit/avnavigationmarkersgroup/init(title:timednavigationmarkers:)
url: https://developer.apple.com/documentation/avkit/avnavigationmarkersgroup/init(title:timednavigationmarkers:)
kind: init
module: AVKit
platforms: "tvOS 9.0+"
---

# init(title:timedNavigationMarkers:)

*Initializer*

Initializes a navigation markers group with the specified title and array of timed navigation markers.

**Availability:** tvOS 9.0+

```swift
init(title: String?, timedNavigationMarkers navigationMarkers: [AVTimedMetadataGroup])
```

## Parameters

- `title`: The title to present for the markers group.
- `navigationMarkers`: The array of timed navigation markers for which the group provides navigation.

## Return Value

A new navigation markers group.

## Discussion

To associate marker groups with an asset for playback, use the [`navigationMarkerGroups`](../../avfoundation/avplayeritem/navigationmarkergroups.md) property of an [`AVPlayerItem`](../../avfoundation/avplayeritem.md) object.

To create a chapter list, pass `nil` for the `title` parameter and set the group as the first item in the player item’s [`navigationMarkerGroups`](../../avfoundation/avplayeritem/navigationmarkergroups.md) array. To provide additional options for navigating media (such as a “Goals Scored” group for a recorded sporting event), provide a unique `title` value for each marker group in the array.

## See Also

### Creating a navigation marker group

- [`init(title:dateRangeNavigationMarkers:)`](init(title_daterangenavigationmarkers_)~354842.md) — Initializes a navigation markers group with the specified title and array of date range navigation markers.
