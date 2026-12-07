---
title: "AVPlayerView"
path: /documentation/avkit/avplayerview
url: https://developer.apple.com/documentation/avkit/avplayerview
kind: class
module: AVKit
platforms: "macOS 10.9+"
---

# AVPlayerView

*Class*

A view that displays content from a player and presents a native user interface to control playback.

**Availability:** macOS 10.9+

```swift
class AVPlayerView
```

## Mentioned in

- [Implementing trimming in a macOS player](implementing-trimming-in-a-macos-player.md)

## Overview

The player view supports several controls styles, ranging from no controls to controls matching the look of QuickTime Player. This makes it easy for you to tailor the presentation to best match your use of the player view. Regardless of the selected controls style, the player view always supports the following standard set of keyboard shortcuts to control playback:

- The Space bar plays and pauses playback.
- The right and left arrow keys step frame-by-frame through the video.
- JKL navigation:
- The J key rewinds. Press it multiple times to cycle through rewind speeds.
- The K key stops playback.
- The L key fast-forwards. Press it multiple times to cycle through fast-forward speeds.

The player view also makes it simple to add trimming capabilities to your player. Call the view’s [`beginTrimming(completionHandler:)`](avplayerview/begintrimming(completionhandler_)~f29b33.md) method to present a trimming UI that matches the QuickTime Player interface.

## Topics

### Customizing the user interface

- [`controlsStyle`](avplayerview/controlsstyle.md) — The player view’s controls style.
- [`AVPlayerViewControlsStyle`](avplayerviewcontrolsstyle.md) — Constants that indicate which user interface controls the view displays.
- [`showsFrameSteppingButtons`](avplayerview/showsframesteppingbuttons.md) — A Boolean value that determines whether the player view displays frame stepping buttons.
- [`showsSharingServiceButton`](avplayerview/showssharingservicebutton.md) — A Boolean value that determines whether the player view displays a sharing service button.
- [`showsFullScreenToggleButton`](avplayerview/showsfullscreentogglebutton.md) — A Boolean value that determines whether the player view displays a full-screen toggle button.
- [`showsTimecodes`](avplayerview/showstimecodes.md) — A Boolean value that determines whether the player view displays timecodes, if available.
- [`contentOverlayView`](avplayerview/contentoverlayview.md) — A view that adds additional custom views between the video content and the controls.
- [`actionPopUpButtonMenu`](avplayerview/actionpopupbuttonmenu.md) — An action pop-up button menu that the player view displays.
- [`updatesNowPlayingInfoCenter`](avplayerview/updatesnowplayinginfocenter.md) — A Boolean value that indicates whether the player view controller updates the Now Playing info center.

### Customizing the video presentation

- [`isReadyForDisplay`](avplayerview/isreadyfordisplay.md) — A Boolean value that indicates whether the current player item’s first video frame is ready for display.
- [`videoBounds`](avplayerview/videobounds.md) — The current size and position of the video image that displays within the player view’s bounds.
- [`videoGravity`](avplayerview/videogravity.md) — A value that determines how the player view displays video content within its bounds.

### Configuring frame analysis

- [`allowsVideoFrameAnalysis`](avplayerview/allowsvideoframeanalysis.md) — A Boolean value that indicates whether to perform video frame analysis.
- [`videoFrameAnalysisTypes`](avplayerview/videoframeanalysistypes.md)
- [`AVVideoFrameAnalysisType`](avvideoframeanalysistype.md) — Constants that define the types of analysis a player view controller may perform on a paused video frame.

### Configuring the playback speed

- [`speeds`](avplayerview/speeds.md) — A list of user-selectable playback speeds to show in the playback speed control.
- [`selectedSpeed`](avplayerview/selectedspeed.md) — The currently selected playback speed.
- [`selectSpeed(_:)`](avplayerview/selectspeed(__)~2b3b1f.md) — Selects a specified playback speed.
- [`AVPlaybackSpeed`](avplaybackspeed.md) — An object that represents a user-selectable playback speed in a playback user interface.

### Configuring picture in picture

- [`allowsPictureInPicturePlayback`](avplayerview/allowspictureinpictureplayback.md) — A Boolean value that determines whether the player view allows Picture in Picture playback.
- [`pictureInPictureDelegate`](avplayerview/pictureinpicturedelegate.md) — The Picture in Picture delegate object.
- [`AVPlayerViewPictureInPictureDelegate`](avplayerviewpictureinpicturedelegate.md) — A protocol that defines the methods to implement to respond to Picture in Picture playback events.

### Magnifying video

- [`allowsMagnification`](avplayerview/allowsmagnification.md) — A Boolean value that indicates whether the magnify gesture changes the video’s view magnification.
- [`magnification`](avplayerview/magnification.md) — The factor by which the video’s view is currently scaled.
- [`setMagnification(_:centeredAt:)`](avplayerview/setmagnification(__centeredat_)~4d8c58.md) — Scales the video’s view by a specified factor, and centers the result on a specified point.

### Displaying the chapter and title

- [`flashChapterNumber(_:chapterTitle:)`](avplayerview/flashchapternumber(__chaptertitle_)~8bf30d.md) — Displays the chapter number and title in the player view for a brief moment.

### Trimming media

- [`canBeginTrimming`](avplayerview/canbegintrimming.md) — A Boolean value that indicates whether the player view can begin trimming.
- [`beginTrimming(completionHandler:)`](avplayerview/begintrimming(completionhandler_)~f29b33.md) — Puts the player view into trimming mode.
- [`AVPlayerViewTrimResult`](avplayerviewtrimresult.md) — Constants that specify an action a user takes when trimming media in a player view.

### Setting the player object

- [`player`](avplayerview/player.md) — The player instance that provides the media content for the view.

### Setting the delegate object

- [`delegate`](avplayerview/delegate.md) — The player view’s delegate object.
- [`AVPlayerViewDelegate`](avplayerviewdelegate.md) — A protocol that defines the methods to implement to participate in the player view’s full-screen presentation life cycle.

### High dynamic range

- [`preferredDisplayDynamicRange`](avplayerview/preferreddisplaydynamicrange.md) — Describes how High Dynamic Range (HDR) video content renders.
- [`AVDisplayDynamicRange`](avdisplaydynamicrange.md) — Describes how High Dynamic Range (HDR) video content renders.

## Relationships

### Inherits From

- [`NSView`](../appkit/nsview.md) — The infrastructure for drawing, printing, and handling events in an app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSAccessibilityElementProtocol`](../appkit/nsaccessibilityelementprotocol.md) — A role-based protocol that declares the minimum interface necessary to interact with an assistive app.
- [`NSAccessibilityProtocol`](../appkit/nsaccessibilityprotocol.md) — The complete list of properties and methods for accessible elements.
- [`NSAnimatablePropertyContainer`](../appkit/nsanimatablepropertycontainer.md) — A set of methods that defines a way to add animation to an existing class with a minimum of API impact.
- [`NSAppearanceCustomization`](../appkit/nsappearancecustomization.md) — A set of methods for getting and setting the appearance attributes of a view.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSDraggingDestination`](../appkit/nsdraggingdestination.md) — A set of methods that the destination object (or recipient) of a dragged image must implement.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Standard player interfaces

- [Playing video content in a standard user interface](playing-video-content-in-a-standard-user-interface.md) — Play media full screen, embedded inline, or in a floating Picture in Picture (PiP) window using a player view controller.
- [Customizing the tvOS playback experience](customizing-the-tvos-playback-experience.md) — Adopt the latest features of the redesigned tvOS player user interface to provide a more streamlined way to watch your content.
- [Adopting the system player interface in visionOS](adopting-the-system-player-interface-in-visionos.md) — Provide an optimized viewing experience for watching 3D video content.
- [`AVPlayerViewController`](avplayerviewcontroller.md) — A view controller that displays content from a player and presents a native user interface to control playback.
- [`AVPlayerViewControllerDelegate`](avplayerviewcontrollerdelegate.md) — A protocol that defines the methods to implement to respond to player view controller events.
- [`AVPlayerViewDelegate`](avplayerviewdelegate.md) — A protocol that defines the methods to implement to participate in the player view’s full-screen presentation life cycle.
- [`VideoPlayer`](videoplayer.md) — A view that displays content from a player and a native user interface to control playback.
