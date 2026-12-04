---
title: "AVGroupExperienceCoordinator"
path: /documentation/avkit/avgroupexperiencecoordinator
url: https://developer.apple.com/documentation/avkit/avgroupexperiencecoordinator
kind: class
module: AVKit
platforms: "visionOS 1.0+"
---

# AVGroupExperienceCoordinator

*Class*

An object that synchronizes viewing environment state across participants in a SharePlay session.

**Availability:** visionOS 1.0+

```swift
@objc(AVGroupExperienceCoordinator) class AVGroupExperienceCoordinator
```

## Overview

Access an experience coordinator by querying a player view controller for its [`groupExperienceCoordinator`](avplayerviewcontroller/groupexperiencecoordinator.md) object.

## Topics

### Coordinating state changes

- [`coordinateWithSession(_:)`](avgroupexperiencecoordinator/coordinatewithsession(__)~805718.md) — Begins coordinating viewing environment state with a group session.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Immersive and multiview media

- [Playing immersive media with AVKit](playing-immersive-media-with-avkit.md) — Adopt the system playback interface to provide an immersive video watching experience.
- [Creating a multiview video playback experience in visionOS](creating-a-multiview-video-playback-experience-in-visionos.md) — Build an interface that plays multiple videos simultaneously and handles transitions to different experience types gracefully.
- [`AVExperienceController`](avexperiencecontroller.md) — An object that controls video experiences.
- [`AVMultiviewManager`](avmultiviewmanager.md) — An object that manages viewing multiple videos at once.
- [`AVViewport`](avviewport.md) — An object that provides configuration options for how the player displays content in different viewing contexts.
- [`AVPortalViewport`](avportalviewport.md) — An object that defines the visual parameters for content displayed within a portal frame.
