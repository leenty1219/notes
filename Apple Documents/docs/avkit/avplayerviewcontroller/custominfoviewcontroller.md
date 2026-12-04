---
title: "customInfoViewController"
path: /documentation/avkit/avplayerviewcontroller/custominfoviewcontroller
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/custominfoviewcontroller
kind: property
module: AVKit
platforms: "tvOS 11.0+ (deprecated 15.0)"
---

# customInfoViewController

*Instance Property*

A view controller that provides client-specific content and controls alongside system-provided information and settings panels.

**Availability:** tvOS 11.0+ (deprecated 15.0)

```swift
var customInfoViewController: UIViewController? { get set }
```

## Discussion

Use [`preferredContentSize`](../../uikit/uiviewcontroller/preferredcontentsize.md) to provide the desired view size for the view.

## See Also

### Customizing the tvOS player UI

- [`playbackControlsIncludeTransportBar`](playbackcontrolsincludetransportbar.md) — A Boolean value that indicates whether the player shows the transport bar and related controls.
- [`playbackControlsIncludeInfoViews`](playbackcontrolsincludeinfoviews.md) — A Boolean value that indicates whether the player presents video metadata, navigation markers, and playback settings views when someone requests them.
- [`transportBarIncludesTitleView`](transportbarincludestitleview.md) — A Boolean value that indicates whether the player user interface shows the title view above the scrubber.
- [`transportBarCustomMenuItems`](transportbarcustommenuitems.md) — An array of actions and menus to display with the default player controls.
- [`customInfoViewControllers`](custominfoviewcontrollers.md) — An array of view controllers to display as content tabs in the player user interface.
- [`infoViewActions`](infoviewactions.md) — An array of actions to present in the Info content view.
- [`contextualActions`](contextualactions.md) — An array of action controls to present contextually during playback.
- [`customOverlayViewController`](customoverlayviewcontroller.md) — A view controller that presents custom content over the player view.
- [`unobscuredContentGuide`](unobscuredcontentguide.md) — A layout guide that represents an area that fixed-position playback controls don’t obscure when visible.
