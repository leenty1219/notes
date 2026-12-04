---
title: "AVNavigationMarkersGroup"
path: /documentation/avkit/avnavigationmarkersgroup
url: https://developer.apple.com/documentation/avkit/avnavigationmarkersgroup
kind: class
module: AVKit
platforms: "tvOS 9.0+"
---

# AVNavigationMarkersGroup

*Class*

A set of markers for navigating playback of an audiovisual presentation.

**Availability:** tvOS 9.0+

```swift
class AVNavigationMarkersGroup
```

## Mentioned in

- [Presenting navigation markers](presenting-navigation-markers.md)

## Overview

The most common form of a navigation markers group is a chapter list; however, you can also provide other sets of markers to allow a user to jump to significant events in the presentation. For example, a “Goals Scored” markers group might summarize key moments in a recorded sporting event. When you associate navigation markers with an [`AVPlayerItem`](../avfoundation/avplayeritem.md) object you present with an [`AVPlayerViewController`](avplayerviewcontroller.md), the user interface provides options for navigating each group.

## Topics

### Creating a navigation marker group

- [`init(title:timedNavigationMarkers:)`](avnavigationmarkersgroup/init(title_timednavigationmarkers_)~a5d8b1.md) — Initializes a navigation markers group with the specified title and array of timed navigation markers.
- [`init(title:dateRangeNavigationMarkers:)`](avnavigationmarkersgroup/init(title_daterangenavigationmarkers_)~354842.md) — Initializes a navigation markers group with the specified title and array of date range navigation markers.

### Inspecting navigation metadata

- [`title`](avnavigationmarkersgroup/title.md) — The title of the marker group.
- [`timedNavigationMarkers`](avnavigationmarkersgroup/timednavigationmarkers.md) — The array of timed navigation markers for which the group provides navigation.
- [`dateRangeNavigationMarkers`](avnavigationmarkersgroup/daterangenavigationmarkers.md) — The array of date range navigation markers for which the group provides navigation.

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

### Interstitials and markers

- [Working with interstitial content](working-with-interstitial-content.md) — Present additional content alongside your main media presentation using HTTP Live Streaming support.
- [Presenting navigation markers](presenting-navigation-markers.md) — Present navigation markers in the Chapters panel to help users quickly navigate your content.
- [`AVInterstitialTimeRange`](avinterstitialtimerange.md) — A time range in an audiovisual presentation for content with an interstitial designation, such as advertisements or legal notices.
