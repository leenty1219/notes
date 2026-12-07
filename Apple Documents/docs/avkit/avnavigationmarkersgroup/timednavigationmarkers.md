---
title: "timedNavigationMarkers"
path: /documentation/avkit/avnavigationmarkersgroup/timednavigationmarkers
url: https://developer.apple.com/documentation/avkit/avnavigationmarkersgroup/timednavigationmarkers
kind: property
module: AVKit
platforms: "tvOS 9.0+"
---

# timedNavigationMarkers

*Instance Property*

The array of timed navigation markers for which the group provides navigation.

**Availability:** tvOS 9.0+

```swift
var timedNavigationMarkers: [AVTimedMetadataGroup]? { get }
```

## Discussion

Returns the array of [`AVTimedMetadataGroup`](../../avfoundation/avtimedmetadatagroup.md) objects managed by this group. This value may be `nil`.

## See Also

### Inspecting navigation metadata

- [`title`](title.md) — The title of the marker group.
- [`dateRangeNavigationMarkers`](daterangenavigationmarkers.md) — The array of date range navigation markers for which the group provides navigation.
