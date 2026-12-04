---
title: "AVExperienceController"
path: /documentation/avkit/avexperiencecontroller
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller
kind: class
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController

*Class*

An object that controls video experiences.

**Availability:** visionOS 2.0+

```swift
@MainActor final class AVExperienceController
```

## Overview

Use this class to control, observe, and respond to experience changes for an [`AVPlayerViewController`](avplayerviewcontroller.md). After you attach an experience controller, the player view controller no longer honors its presentation APIs. Using the other presentation APIs may preclude the use of this class.

## Topics

### Configuring the experience

- [`allowedExperiences`](avexperiencecontroller/allowedexperiences.md) — The set of experiences the app supports.
- [`availableExperiences`](avexperiencecontroller/availableexperiences.md) — The allowed experiences that are available to use on the device at this time.
- [`AVExperienceController.Experiences`](avexperiencecontroller/experiences.md) — A structure that represents a collection of experiences to use with an experience controller.
- [`experience`](avexperiencecontroller/experience-swift.property.md) — The current experience.
- [`AVExperienceController.Experience`](avexperiencecontroller/experience-swift.enum.md) — The types of experiences the system supports.
- [`configuration`](avexperiencecontroller/configuration-swift.property.md) — The configuration options per experience.
- [`AVExperienceController.Configuration`](avexperiencecontroller/configuration-swift.struct.md) — Options that configure each experience.

### Transitioning experiences

- [`AVExperienceController.TransitionGroup`](avexperiencecontroller/transitiongroup.md) — A group of experience transitions that prepare concurrently and run simultaneously as a single visual transition.
- [`withTransitionGroup(body:)`](avexperiencecontroller/withtransitiongroup(body_)~7714e7.md) — Coordinates multiple experience transitions to perform together as a single visual transition.
- [`transition(to:)`](avexperiencecontroller/transition(to_)~3c41b3.md) — Transitions the video to a different experience.

### Configuring a delegate

- [`delegate`](avexperiencecontroller/delegate-swift.property.md) — A delegate object for the experience controller.
- [`AVExperienceController.Delegate`](avexperiencecontroller/delegate-swift.protocol.md) — A protocol that defines the methods to implement to respond to experience changes.

### Structures

- [`AVExperienceController.ExpandedConfiguration`](avexperiencecontroller/expandedconfiguration.md) — A structure that specifies options for an expanded experience.
- [`AVExperienceController.TransitionContext`](avexperiencecontroller/transitioncontext.md) — The state of the transition that the system provides to the delegate object.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Immersive and multiview media

- [Playing immersive media with AVKit](playing-immersive-media-with-avkit.md) — Adopt the system playback interface to provide an immersive video watching experience.
- [Creating a multiview video playback experience in visionOS](creating-a-multiview-video-playback-experience-in-visionos.md) — Build an interface that plays multiple videos simultaneously and handles transitions to different experience types gracefully.
- [`AVMultiviewManager`](avmultiviewmanager.md) — An object that manages viewing multiple videos at once.
- [`AVGroupExperienceCoordinator`](avgroupexperiencecoordinator.md) — An object that synchronizes viewing environment state across participants in a SharePlay session.
- [`AVViewport`](avviewport.md) — An object that provides configuration options for how the player displays content in different viewing contexts.
- [`AVPortalViewport`](avportalviewport.md) — An object that defines the visual parameters for content displayed within a portal frame.
