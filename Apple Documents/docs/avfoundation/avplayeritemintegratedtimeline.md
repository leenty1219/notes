---
title: "AVPlayerItemIntegratedTimeline"
path: /documentation/avfoundation/avplayeritemintegratedtimeline
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVPlayerItemIntegratedTimeline

*Class*

An object that models the timeline and playback sequence of a primary player item and scheduled interstitial events.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class AVPlayerItemIntegratedTimeline
```

## Overview

The timeline models all regions to traverse during playback. A player may not present portions of the primary item when exiting an interstitial event with a positive resumption offset.

## Topics

### Inspecting snapshots

- [`currentSnapshot`](avplayeritemintegratedtimeline/currentsnapshot.md) — An immutable representation of the timeline state at time of request.
- [`AVPlayerItemIntegratedTimelineSnapshot`](avplayeritemintegratedtimelinesnapshot.md) — An immutable representation of inspectable details of an integrated timeline object.
- [`snapshotsOutOfSyncNotification`](avplayeritemintegratedtimeline/snapshotsoutofsyncnotification.md) — A notification the system posts when the snapshot objects provided by this timeline become out of sync with the current timeline state.

### Inspecting the time and date

- [`currentTime`](avplayeritemintegratedtimeline/currenttime.md) — The current time on the integrated timeline.
- [`currentDate`](avplayeritemintegratedtimeline/currentdate.md) — The current date of playback.

### Seeking

- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](avplayeritemintegratedtimeline/seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Seeks to a particular time in the integrated time domain.
- [`seek(to:completionHandler:)`](avplayeritemintegratedtimeline/seek(to_completionhandler_)~24617d.md) — Seeks to a particular date in the integrated time domain.

### Observing time changes

- [`periodicTimes(forInterval:)`](avplayeritemintegratedtimeline/periodictimes(forinterval_)~1460c8.md) — Returns an asynchronous sequence of times periodically as playback progresses.
- [`boundaryTimes(for:offsetsIntoSegment:)`](avplayeritemintegratedtimeline/boundarytimes(for_offsetsintosegment_)~9a5253.md) — Returns an asynchronous sequence of times whenever playback reaches a segment time in the segment.
- [`AVPlayerItemIntegratedTimeline.BoundaryTimes`](avplayeritemintegratedtimeline/boundarytimes.md) — An asynchronous sequence of boundary time values.
- [`AVPlayerItemIntegratedTimeline.PeriodicTimes`](avplayeritemintegratedtimeline/periodictimes.md) — An asynchronous sequence of periodic time values.
- [`AVPlayerItemIntegratedTimelineObserver`](avplayeritemintegratedtimelineobserver.md) — A protocol for objects that perform timeline observations.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Interstitials

- [Providing an integrated view of your timeline when playing HLS interstitials](providing-an-integrated-view-of-your-timeline-when-playing-hls-interstitials.md) — Go beyond simple ad insertion with point and fill occupancy HLS interstitials.
- [`AVPlayerInterstitialEvent`](avplayerinterstitialevent.md) — An object that provides instructions for how a player presents interstitial content.
- [`AVPlayerInterstitialEventController`](avplayerinterstitialeventcontroller.md) — An object that schedules interstitial events for items played by the primary player.
- [`AVPlayerInterstitialEventMonitor`](avplayerinterstitialeventmonitor.md) — An object that monitors the scheduling and progress of interstitial events.
- [`AVPlayerInterstitialEventMonitorScheduleRequestErrorKey`](avplayerinterstitialeventmonitorschedulerequesterrorkey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSError. Absent if the request succeeded
- [`AVPlayerInterstitialEventMonitorScheduleRequestIdentifierKey`](avplayerinterstitialeventmonitorschedulerequestidentifierkey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSString.
- [`AVPlayerInterstitialEventMonitorScheduleRequestResponseKey`](avplayerinterstitialeventmonitorschedulerequestresponsekey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSData. Absent if the request failed.
