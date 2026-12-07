---
title: "contentOverlayView"
path: /documentation/avkit/avplayerview/contentoverlayview
url: https://developer.apple.com/documentation/avkit/avplayerview/contentoverlayview
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# contentOverlayView

*Instance Property*

A view that adds additional custom views between the video content and the controls.

**Availability:** macOS 10.10+

```swift
var contentOverlayView: NSView? { get }
```

## See Also

### Customizing the user interface

- [`controlsStyle`](controlsstyle.md) — The player view’s controls style.
- [`AVPlayerViewControlsStyle`](../avplayerviewcontrolsstyle.md) — Constants that indicate which user interface controls the view displays.
- [`showsFrameSteppingButtons`](showsframesteppingbuttons.md) — A Boolean value that determines whether the player view displays frame stepping buttons.
- [`showsSharingServiceButton`](showssharingservicebutton.md) — A Boolean value that determines whether the player view displays a sharing service button.
- [`showsFullScreenToggleButton`](showsfullscreentogglebutton.md) — A Boolean value that determines whether the player view displays a full-screen toggle button.
- [`showsTimecodes`](showstimecodes.md) — A Boolean value that determines whether the player view displays timecodes, if available.
- [`actionPopUpButtonMenu`](actionpopupbuttonmenu.md) — An action pop-up button menu that the player view displays.
- [`updatesNowPlayingInfoCenter`](updatesnowplayinginfocenter.md) — A Boolean value that indicates whether the player view controller updates the Now Playing info center.
