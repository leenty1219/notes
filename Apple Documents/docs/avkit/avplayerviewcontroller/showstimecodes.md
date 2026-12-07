---
title: "showsTimecodes"
path: /documentation/avkit/avplayerviewcontroller/showstimecodes
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/showstimecodes
kind: property
module: AVKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# showsTimecodes

*Instance Property*

A Boolean value that determines whether the player view displays timecodes, if available.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var showsTimecodes: Bool { get set }
```

## Discussion

The default value is `false`.

## See Also

### Configuring presentation

- [`showsPlaybackControls`](showsplaybackcontrols.md) — A Boolean value that indicates whether the player view controller shows playback controls.
- [`contentOverlayView`](contentoverlayview.md) — A view that displays between the video content and the playback controls.
- [`videoGravity`](videogravity.md) — A string that specifies how the video displays within the bounds of the view controller’s view.
- [`videoBounds`](videobounds.md) — The size and position of the video image within the bounds of the view controller’s view.
- [`appliesPreferredDisplayCriteriaAutomatically`](appliespreferreddisplaycriteriaautomatically.md) — A Boolean value that indicates whether the view controller automatically sets the screen’s display criteria to match that of the currently playing asset.
