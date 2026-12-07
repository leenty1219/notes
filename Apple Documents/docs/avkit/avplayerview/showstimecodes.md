---
title: "showsTimecodes"
path: /documentation/avkit/avplayerview/showstimecodes
url: https://developer.apple.com/documentation/avkit/avplayerview/showstimecodes
kind: property
module: AVKit
platforms: "macOS 10.15+"
---

# showsTimecodes

*Instance Property*

A Boolean value that determines whether the player view displays timecodes, if available.

**Availability:** macOS 10.15+

```swift
var showsTimecodes: Bool { get set }
```

## Discussion

The default value is `false`.

## See Also

### Customizing the user interface

- [`controlsStyle`](controlsstyle.md) — The player view’s controls style.
- [`AVPlayerViewControlsStyle`](../avplayerviewcontrolsstyle.md) — Constants that indicate which user interface controls the view displays.
- [`showsFrameSteppingButtons`](showsframesteppingbuttons.md) — A Boolean value that determines whether the player view displays frame stepping buttons.
- [`showsSharingServiceButton`](showssharingservicebutton.md) — A Boolean value that determines whether the player view displays a sharing service button.
- [`showsFullScreenToggleButton`](showsfullscreentogglebutton.md) — A Boolean value that determines whether the player view displays a full-screen toggle button.
- [`contentOverlayView`](contentoverlayview.md) — A view that adds additional custom views between the video content and the controls.
- [`actionPopUpButtonMenu`](actionpopupbuttonmenu.md) — An action pop-up button menu that the player view displays.
- [`updatesNowPlayingInfoCenter`](updatesnowplayinginfocenter.md) — A Boolean value that indicates whether the player view controller updates the Now Playing info center.
