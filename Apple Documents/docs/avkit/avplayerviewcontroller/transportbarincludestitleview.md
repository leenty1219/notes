---
title: "transportBarIncludesTitleView"
path: /documentation/avkit/avplayerviewcontroller/transportbarincludestitleview
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/transportbarincludestitleview
kind: property
module: AVKit
platforms: "tvOS 15.0+"
---

# transportBarIncludesTitleView

*Instance Property*

A Boolean value that indicates whether the player user interface shows the title view above the scrubber.

**Availability:** tvOS 15.0+

```swift
var transportBarIncludesTitleView: Bool { get set }
```

## Mentioned in

- [Customizing the tvOS playback experience](../customizing-the-tvos-playback-experience.md)

## Discussion

By default, the player presents a title view. This view displays title ([`commonIdentifierTitle`](../../avfoundation/avmetadataidentifier/commonidentifiertitle.md)) and subtitle ([`iTunesMetadataTrackSubTitle`](../../avfoundation/avmetadataidentifier/itunesmetadatatracksubtitle.md)) metadata embedded in a media asset or set as a player item’s [`externalMetadata`](../../avfoundation/avplayeritem/externalmetadata.md).

The view controller ignores this property when [`playbackControlsIncludeTransportBar`](playbackcontrolsincludetransportbar.md) is `false`.

## See Also

### Customizing the tvOS player UI

- [`playbackControlsIncludeTransportBar`](playbackcontrolsincludetransportbar.md) — A Boolean value that indicates whether the player shows the transport bar and related controls.
- [`playbackControlsIncludeInfoViews`](playbackcontrolsincludeinfoviews.md) — A Boolean value that indicates whether the player presents video metadata, navigation markers, and playback settings views when someone requests them.
- [`transportBarCustomMenuItems`](transportbarcustommenuitems.md) — An array of actions and menus to display with the default player controls.
- [`customInfoViewControllers`](custominfoviewcontrollers.md) — An array of view controllers to display as content tabs in the player user interface.
- [`infoViewActions`](infoviewactions.md) — An array of actions to present in the Info content view.
- [`contextualActions`](contextualactions.md) — An array of action controls to present contextually during playback.
- [`customOverlayViewController`](customoverlayviewcontroller.md) — A view controller that presents custom content over the player view.
- [`unobscuredContentGuide`](unobscuredcontentguide.md) — A layout guide that represents an area that fixed-position playback controls don’t obscure when visible.
- [`customInfoViewController`](custominfoviewcontroller.md) — A view controller that provides client-specific content and controls alongside system-provided information and settings panels. *(deprecated)*
