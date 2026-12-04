---
title: "controlsStyle"
path: /documentation/avkit/avplayerview/controlsstyle
url: https://developer.apple.com/documentation/avkit/avplayerview/controlsstyle
kind: property
module: AVKit
platforms: "macOS 10.9+"
---

# controlsStyle

*Instance Property*

The player view’s controls style.

**Availability:** macOS 10.9+

```swift
var controlsStyle: AVPlayerViewControlsStyle { get set }
```

## Discussion

The player view supports several different control styles that you can use to customize the player view’s appearance and behavior. See [`AVPlayerViewControlsStyle`](../avplayerviewcontrolsstyle.md) for the possible values.

## See Also

### Customizing the user interface

- [`AVPlayerViewControlsStyle`](../avplayerviewcontrolsstyle.md) — Constants that indicate which user interface controls the view displays.
- [`showsFrameSteppingButtons`](showsframesteppingbuttons.md) — A Boolean value that determines whether the player view displays frame stepping buttons.
- [`showsSharingServiceButton`](showssharingservicebutton.md) — A Boolean value that determines whether the player view displays a sharing service button.
- [`showsFullScreenToggleButton`](showsfullscreentogglebutton.md) — A Boolean value that determines whether the player view displays a full-screen toggle button.
- [`showsTimecodes`](showstimecodes.md) — A Boolean value that determines whether the player view displays timecodes, if available.
- [`contentOverlayView`](contentoverlayview.md) — A view that adds additional custom views between the video content and the controls.
- [`actionPopUpButtonMenu`](actionpopupbuttonmenu.md) — An action pop-up button menu that the player view displays.
- [`updatesNowPlayingInfoCenter`](updatesnowplayinginfocenter.md) — A Boolean value that indicates whether the player view controller updates the Now Playing info center.
