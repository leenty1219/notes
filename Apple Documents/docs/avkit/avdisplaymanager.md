---
title: "AVDisplayManager"
path: /documentation/avkit/avdisplaymanager
url: https://developer.apple.com/documentation/avkit/avdisplaymanager
kind: class
module: AVKit
platforms: "tvOS 11.2+, visionOS 1.0+"
---

# AVDisplayManager

*Class*

A tvOS management object that controls whether a TV switches modes to match the video’s native mode.

**Availability:** tvOS 11.2+, visionOS 1.0+

```swift
class AVDisplayManager
```

## Overview

If you set the display manager’s [`preferredDisplayCriteria`](avdisplaymanager/preferreddisplaycriteria.md), when a user enables a Match Content setting, the TV attempts to change modes to match the currently playing video’s native display criteria.

> **Important**
>
>  Don’t directly instantiate a display manager object. Instead, access the current instance from the key window’s [`avDisplayManager`](../uikit/uiwindow/avdisplaymanager.md) property.

## Topics

### Matching a video’s native display mode

- [`preferredDisplayCriteria`](avdisplaymanager/preferreddisplaycriteria.md) — A hint for the TV to set the display mode to best match the currently playing content’s display criteria.
- [`isDisplayCriteriaMatchingEnabled`](avdisplaymanager/isdisplaycriteriamatchingenabled.md) — A Boolean value that indicates whether the user has enabled display critera matching.
- [`isDisplayModeSwitchInProgress`](avdisplaymanager/isdisplaymodeswitchinprogress.md) — A Boolean value that indicates whether a display mode switch is in progress.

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

### Display management

- [`AVDisplayDynamicRange`](avdisplaydynamicrange.md) — Describes how High Dynamic Range (HDR) video content renders.
