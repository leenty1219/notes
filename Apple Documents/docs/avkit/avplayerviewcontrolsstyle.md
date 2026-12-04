---
title: "AVPlayerViewControlsStyle"
path: /documentation/avkit/avplayerviewcontrolsstyle
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrolsstyle
kind: enum
module: AVKit
platforms: "macOS 10.9+"
---

# AVPlayerViewControlsStyle

*Enumeration*

Constants that indicate which user interface controls the view displays.

**Availability:** macOS 10.9+

```swift
enum AVPlayerViewControlsStyle
```

## Topics

### Creating a controls style

- [`init(rawValue:)`](avplayerviewcontrolsstyle/init(rawvalue_)~856649.md)

### Controls styles

- [`AVPlayerViewControlsStyle.none`](avplayerviewcontrolsstyle/none.md) — The view displays no playback controls.
- [`AVPlayerViewControlsStyle.inline`](avplayerviewcontrolsstyle/inline.md) — The view displays playback controls in a bar along the view’s bottom edge.
- [`AVPlayerViewControlsStyle.floating`](avplayerviewcontrolsstyle/floating.md) — The view displays playback controls in a floating window over the video content.
- [`AVPlayerViewControlsStyle.minimal`](avplayerviewcontrolsstyle/minimal.md) — The view presents basic controls to play and pause playback.
- [`default`](avplayerviewcontrolsstyle/default.md) — The view’s default controls style.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Customizing the user interface

- [`controlsStyle`](avplayerview/controlsstyle.md) — The player view’s controls style.
- [`showsFrameSteppingButtons`](avplayerview/showsframesteppingbuttons.md) — A Boolean value that determines whether the player view displays frame stepping buttons.
- [`showsSharingServiceButton`](avplayerview/showssharingservicebutton.md) — A Boolean value that determines whether the player view displays a sharing service button.
- [`showsFullScreenToggleButton`](avplayerview/showsfullscreentogglebutton.md) — A Boolean value that determines whether the player view displays a full-screen toggle button.
- [`showsTimecodes`](avplayerview/showstimecodes.md) — A Boolean value that determines whether the player view displays timecodes, if available.
- [`contentOverlayView`](avplayerview/contentoverlayview.md) — A view that adds additional custom views between the video content and the controls.
- [`actionPopUpButtonMenu`](avplayerview/actionpopupbuttonmenu.md) — An action pop-up button menu that the player view displays.
- [`updatesNowPlayingInfoCenter`](avplayerview/updatesnowplayinginfocenter.md) — A Boolean value that indicates whether the player view controller updates the Now Playing info center.
