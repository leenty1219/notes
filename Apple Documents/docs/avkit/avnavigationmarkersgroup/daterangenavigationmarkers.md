---
title: "dateRangeNavigationMarkers"
path: /documentation/avkit/avnavigationmarkersgroup/daterangenavigationmarkers
url: https://developer.apple.com/documentation/avkit/avnavigationmarkersgroup/daterangenavigationmarkers
kind: property
module: AVKit
platforms: "tvOS 9.0+"
---

# dateRangeNavigationMarkers

*Instance Property*

The array of date range navigation markers for which the group provides navigation.

**Availability:** tvOS 9.0+

```swift
var dateRangeNavigationMarkers: [AVDateRangeMetadataGroup]? { get }
```

## Discussion

Returns the array of [`AVDateRangeMetadataGroup`](../../avfoundation/avdaterangemetadatagroup.md) objects managed by this group. This value may be `nil`.

## See Also

### Inspecting navigation metadata

- [`title`](title.md) — The title of the marker group.
- [`timedNavigationMarkers`](timednavigationmarkers.md) — The array of timed navigation markers for which the group provides navigation.
