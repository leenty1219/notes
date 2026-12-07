---
title: "AVPlayerViewController"
path: /documentation/avkit/avplayerviewcontroller
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller
kind: class
module: AVKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# AVPlayerViewController

*Class*

A view controller that displays content from a player and presents a native user interface to control playback.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
@MainActor class AVPlayerViewController
```

## Mentioned in

- [Adopting the system player interface in visionOS](adopting-the-system-player-interface-in-visionos.md)
- [Customizing the tvOS playback experience](customizing-the-tvos-playback-experience.md)
- [Adopting Picture in Picture in a custom player](adopting-picture-in-picture-in-a-custom-player.md)
- [Trimming and exporting media in visionOS](trimming-and-exporting-media-in-visionos.md)
- [Working with interstitial content](working-with-interstitial-content.md)
- [Adopting Picture in Picture in a standard player](adopting-picture-in-picture-in-a-standard-player.md)

## Overview

A player view controller makes it simple to add media playback capabilities to your app that match the styling and features of the native system players. Using this object also means that your app automatically adopts the new features and styling of future operating system releases.

> **Important**
>
>  The framework doesn’t support subclassing `AVPlayerViewController`.

### Support AirPlay

AirPlay lets people stream media to Apple TV, HomePod, and AirPlay 2-compatible speakers and smart TVs. A player view controller supports AirPlay automatically, but you need to configure your app to enable it. See [Configuring your app for media playback](../avfoundation/configuring-your-app-for-media-playback.md) for more information about configuring your app for background playback.

### Adopt Picture in Picture playback

`AVPlayerViewController` provides Picture in Picture (PiP) playback in iOS and tvOS. PiP playback lets people minimize the video player to a small floating window so they can perform other activities in the primary app or in another app.

> **Note**
>
> To enable PiP playback in your macOS app, use [`AVPlayerView`](avplayerview.md).

### Customize the tvOS playback experience

`AVPlayerViewController` in tvOS brings advanced Siri Remote control features to your app. This support lets people play and navigate your content, and access supporting features like subtitles and alternate audio tracks. This object also provides support for using Siri Remote voice commands, such as “Skip ahead 15 seconds” and “What did they say?” to control playback of your content.

AVKit for tvOS extends the features of `AVPlayerViewController` and [`AVPlayerItem`](../avfoundation/avplayeritem.md) to provide additional ways to navigate and present content. Features unique to the tvOS player user interface include:

- Navigation Marker Groups. A group of navigation markers that allow a viewer to jump between significant events in the media timeline. The most common type of navigation marker group is a chapter list, but you can also create additional or alternative means of navigation — for example, to allow someone to quickly jump between key moments in a recorded sporting event. The player view controller lets a person choose between multiple marker groups for navigating through the media timeline.

Use the [`AVNavigationMarkersGroup`](avnavigationmarkersgroup.md) class to create and describe navigation markers, and then use the [`navigationMarkerGroups`](../avfoundation/avplayeritem/navigationmarkergroups.md) property to associate marker groups with the current `AVPlayerItem` object.

- Interstitial Content. Some content might not relate to the main content that your app presents, or might have different presentation requirements. For example, you might not allow people to skip over advertisements when scrubbing through the playback timeline, or to skip mandatory legal notices.

Use the [`AVInterstitialTimeRange`](avinterstitialtimerange.md) class to describe interstitial content, and the [`interstitialTimeRanges`](../avfoundation/avplayeritem/interstitialtimeranges.md) property to associate those time ranges with the current `AVPlayerItem` object.

- Content Proposals. When presenting serialized content, like a TV show, you often want to propose additional content for someone to watch when the current episode ends. It’s straightforward to add this functionality to your app using content proposals.

Use the [`AVContentProposal`](avcontentproposal.md) class to describe the proposed content, and set it as the [`nextContentProposal`](../avfoundation/avplayeritem/nextcontentproposal.md) property of the current `AVPlayerItem` object. You can implement the methods of the player view controller’s [`delegate`](avplayerviewcontroller/delegate.md) object to prepare to present a content proposal, and perform actions in response to someone accepting, rejecting, or deferring the proposal.

## Topics

### Configuring presentation

- [`showsPlaybackControls`](avplayerviewcontroller/showsplaybackcontrols.md) — A Boolean value that indicates whether the player view controller shows playback controls.
- [`contentOverlayView`](avplayerviewcontroller/contentoverlayview.md) — A view that displays between the video content and the playback controls.
- [`videoGravity`](avplayerviewcontroller/videogravity.md) — A string that specifies how the video displays within the bounds of the view controller’s view.
- [`videoBounds`](avplayerviewcontroller/videobounds.md) — The size and position of the video image within the bounds of the view controller’s view.
- [`showsTimecodes`](avplayerviewcontroller/showstimecodes.md) — A Boolean value that determines whether the player view displays timecodes, if available.
- [`appliesPreferredDisplayCriteriaAutomatically`](avplayerviewcontroller/appliespreferreddisplaycriteriaautomatically.md) — A Boolean value that indicates whether the view controller automatically sets the screen’s display criteria to match that of the currently playing asset.

### Customizing the tvOS player UI

- [`playbackControlsIncludeTransportBar`](avplayerviewcontroller/playbackcontrolsincludetransportbar.md) — A Boolean value that indicates whether the player shows the transport bar and related controls.
- [`playbackControlsIncludeInfoViews`](avplayerviewcontroller/playbackcontrolsincludeinfoviews.md) — A Boolean value that indicates whether the player presents video metadata, navigation markers, and playback settings views when someone requests them.
- [`transportBarIncludesTitleView`](avplayerviewcontroller/transportbarincludestitleview.md) — A Boolean value that indicates whether the player user interface shows the title view above the scrubber.
- [`transportBarCustomMenuItems`](avplayerviewcontroller/transportbarcustommenuitems.md) — An array of actions and menus to display with the default player controls.
- [`customInfoViewControllers`](avplayerviewcontroller/custominfoviewcontrollers.md) — An array of view controllers to display as content tabs in the player user interface.
- [`infoViewActions`](avplayerviewcontroller/infoviewactions.md) — An array of actions to present in the Info content view.
- [`contextualActions`](avplayerviewcontroller/contextualactions.md) — An array of action controls to present contextually during playback.
- [`customOverlayViewController`](avplayerviewcontroller/customoverlayviewcontroller.md) — A view controller that presents custom content over the player view.
- [`unobscuredContentGuide`](avplayerviewcontroller/unobscuredcontentguide.md) — A layout guide that represents an area that fixed-position playback controls don’t obscure when visible.
- [`customInfoViewController`](avplayerviewcontroller/custominfoviewcontroller.md) — A view controller that provides client-specific content and controls alongside system-provided information and settings panels. *(deprecated)*

### Configuring the visionOS player UI

- [`infoViewActions`](avplayerviewcontroller/infoviewactions.md) — An array of actions to present in the Info content view.
- [`customInfoViewControllers`](avplayerviewcontroller/custominfoviewcontrollers.md) — An array of view controllers to display as content tabs in the player user interface.
- [`contextualActions`](avplayerviewcontroller/contextualactions.md) — An array of action controls to present contextually during playback.
- [`contextualActionsInfoView`](avplayerviewcontroller/contextualactionsinfoview.md) — A view the system shows adjacent to the contextual actions that’s suitable for showing related information.
- [`contextualActionsPreviewImage`](avplayerviewcontroller/contextualactionspreviewimage.md) — An image to show alongside the contextual actions.
- [`requiresMonoscopicViewingMode`](avplayerviewcontroller/requiresmonoscopicviewingmode.md) — A Boolean value that indicates whether to permit playback of 2D video content only.
- [`experienceController`](avplayerviewcontroller/experiencecontroller.md) — The experience controller for this view controller.
- [`groupExperienceCoordinator`](avplayerviewcontroller/groupexperiencecoordinator.md) — The group experience coordinator for this view controller.
- [`viewport`](avplayerviewcontroller/viewport.md) — A configuration object that manages viewport settings for different presentation modes.
- [`AVViewport`](avviewport.md) — An object that provides configuration options for how the player displays content in different viewing contexts.

### Presenting the visionOS trimming UI

- [`canBeginTrimming`](avplayerviewcontroller/canbegintrimming.md) — A Boolean value that indicates whether the current media supports trimming.
- [`beginTrimming(completionHandler:)`](avplayerviewcontroller/begintrimming(completionhandler_)~f29b33.md) — Presents the system trimming interface controls inside the player view.

### Configuring frame analysis

- [`allowsVideoFrameAnalysis`](avplayerviewcontroller/allowsvideoframeanalysis.md) — A Boolean value that indicates whether to perform video frame analysis.
- [`toggleLookupAction`](avplayerviewcontroller/togglelookupaction.md) — An action that enables the visual lookup interface.
- [`videoFrameAnalysisTypes`](avplayerviewcontroller/videoframeanalysistypes.md) — The types of analysis a player view controller performs on a paused video frame.
- [`AVVideoFrameAnalysisType`](avvideoframeanalysistype.md) — Constants that define the types of analysis a player view controller may perform on a paused video frame.

### Configuring playback speed

- [`speeds`](avplayerviewcontroller/speeds.md) — A list of user-selectable playback speeds to show in the playback speed control.
- [`selectedSpeed`](avplayerviewcontroller/selectedspeed.md) — The currently selected playback speed.
- [`selectSpeed(_:)`](avplayerviewcontroller/selectspeed(__)~2b3b1f.md) — Selects a specified playback speed.
- [`AVPlaybackSpeed`](avplaybackspeed.md) — An object that represents a user-selectable playback speed in a playback user interface.

### Configuring Picture in Picture

- [`allowsPictureInPicturePlayback`](avplayerviewcontroller/allowspictureinpictureplayback.md) — A Boolean value that indicates whether the player allows Picture in Picture playback.
- [`canStartPictureInPictureAutomaticallyFromInline`](avplayerviewcontroller/canstartpictureinpictureautomaticallyfrominline.md) — A Boolean value that indicates whether Picture in Picture starts automatically when transitioning to the background when the view controller presents its content inline.

### Managing full-screen behavior

- [`entersFullScreenWhenPlaybackBegins`](avplayerviewcontroller/entersfullscreenwhenplaybackbegins.md) — A Boolean value that determines whether the player automatically displays in full screen when someone taps the Play button.
- [`exitsFullScreenWhenPlaybackEnds`](avplayerviewcontroller/exitsfullscreenwhenplaybackends.md) — A Boolean value that indicates whether the player exits full-screen mode when playback ends.

### Managing subtitles

- [`allowedSubtitleOptionLanguages`](avplayerviewcontroller/allowedsubtitleoptionlanguages.md) — An array of language codes that restrict the set of subtitle languages available.
- [`requiresFullSubtitles`](avplayerviewcontroller/requiresfullsubtitles.md) — A Boolean value that indicates whether someone can disable the display of subtitles.
- [`mediaCharacteristicsForSupportedCustomMediaSelectionSchemes`](avplayerviewcontroller/mediacharacteristicsforsupportedcustommediaselectionschemes.md)

### Preventing navigation

- [`requiresLinearPlayback`](avplayerviewcontroller/requireslinearplayback.md) — A Boolean value that determines whether the player allows someone to skip media content.

### Configuring skipping behavior

- [`isSkipForwardEnabled`](avplayerviewcontroller/isskipforwardenabled.md) — A Boolean value that indicates whether forward-skipping is available.
- [`isSkipBackwardEnabled`](avplayerviewcontroller/isskipbackwardenabled.md) — A Boolean value that indicates whether backward-skipping is available.
- [`skippingBehavior`](avplayerviewcontroller/skippingbehavior.md) — The behavior that skipping gestures perform.
- [`AVPlayerViewControllerSkippingBehavior`](avplayerviewcontrollerskippingbehavior.md) — Constants that represent the player view controller’s skipping behavior.

### Determining display readiness

- [`isReadyForDisplay`](avplayerviewcontroller/isreadyfordisplay.md) — A Boolean value that indicates whether the player item’s first video frame is ready for display.

### Updating Now Playing information

- [`updatesNowPlayingInfoCenter`](avplayerviewcontroller/updatesnowplayinginfocenter.md) — A Boolean value that indicates whether the view controller updates Now Playing information.

### Proposing additional content

- [`contentProposalViewController`](avplayerviewcontroller/contentproposalviewcontroller.md) — The view controller responsible for the presentation of content proposals.

### Accessing the player

- [`player`](avplayerviewcontroller/player.md) — The player object that provides the media content for the view controller to display.

### Accessing the delegate object

- [`delegate`](avplayerviewcontroller/delegate.md) — The delegate object for the player view controller.

### Configuring pixel buffers

- [`pixelBufferAttributes`](avplayerviewcontroller/pixelbufferattributes.md) — The pixel buffer attributes of the video frames the view controller presents.

### High dynamic range

- [`preferredDisplayDynamicRange`](avplayerviewcontroller/preferreddisplaydynamicrange.md) — Describes how High Dynamic Range (HDR) video content renders.
- [`AVDisplayDynamicRange`](avdisplaydynamicrange.md) — Describes how High Dynamic Range (HDR) video content renders.

## Relationships

### Inherits From

- [`UIViewController`](../uikit/uiviewcontroller.md) — An object that manages a view hierarchy for your UIKit app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UIContentContainer`](../uikit/uicontentcontainer.md) — A set of methods for adapting the contents of your view controllers to size and trait changes.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIPasteConfigurationSupporting`](../uikit/uipasteconfigurationsupporting.md) — The interface that determines whether a responder object supports paste configuration.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UIStateRestoring`](../uikit/uistaterestoring.md) — Methods for adding objects to your state restoration archives.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.

## See Also

### Standard player interfaces

- [Playing video content in a standard user interface](playing-video-content-in-a-standard-user-interface.md) — Play media full screen, embedded inline, or in a floating Picture in Picture (PiP) window using a player view controller.
- [Customizing the tvOS playback experience](customizing-the-tvos-playback-experience.md) — Adopt the latest features of the redesigned tvOS player user interface to provide a more streamlined way to watch your content.
- [Adopting the system player interface in visionOS](adopting-the-system-player-interface-in-visionos.md) — Provide an optimized viewing experience for watching 3D video content.
- [`AVPlayerViewControllerDelegate`](avplayerviewcontrollerdelegate.md) — A protocol that defines the methods to implement to respond to player view controller events.
- [`AVPlayerView`](avplayerview.md) — A view that displays content from a player and presents a native user interface to control playback.
- [`AVPlayerViewDelegate`](avplayerviewdelegate.md) — A protocol that defines the methods to implement to participate in the player view’s full-screen presentation life cycle.
- [`VideoPlayer`](videoplayer.md) — A view that displays content from a player and a native user interface to control playback.
