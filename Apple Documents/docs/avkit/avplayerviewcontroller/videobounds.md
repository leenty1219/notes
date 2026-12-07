---
title: "videoBounds"
path: /documentation/avkit/avplayerviewcontroller/videobounds
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/videobounds
kind: property
module: AVKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# videoBounds

*Instance Property*

The size and position of the video image within the bounds of the view controller’s view.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var videoBounds: CGRect { get }
```

## Discussion

The size and position of this rectangle depend on the aspect ratio of the media (like 16:9 or 4:3), the bounds of the player view controller’s view, and the view controller’s [`videoGravity`](videogravity.md).

This property is key-value observable.

## See Also

### Configuring presentation

- [`showsPlaybackControls`](showsplaybackcontrols.md) — A Boolean value that indicates whether the player view controller shows playback controls.
- [`contentOverlayView`](contentoverlayview.md) — A view that displays between the video content and the playback controls.
- [`videoGravity`](videogravity.md) — A string that specifies how the video displays within the bounds of the view controller’s view.
- [`showsTimecodes`](showstimecodes.md) — A Boolean value that determines whether the player view displays timecodes, if available.
- [`appliesPreferredDisplayCriteriaAutomatically`](appliespreferreddisplaycriteriaautomatically.md) — A Boolean value that indicates whether the view controller automatically sets the screen’s display criteria to match that of the currently playing asset.
