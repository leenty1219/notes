---
title: "AVPlayerInterstitialEventController"
path: /documentation/avfoundation/avplayerinterstitialeventcontroller
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventcontroller
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVPlayerInterstitialEventController

*Class*

An object that schedules interstitial events for items played by the primary player.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class AVPlayerInterstitialEventController
```

## Overview

This class is a subclass of [`AVPlayerInterstitialEventMonitor`](avplayerinterstitialeventmonitor.md) that you use to manage the schedule of interstitial events to present during playback of primary content.

> **Important**
>
>  Creating an event controller and setting a schedule causes playback to ignore interstitial events present in the source media.

## Topics

### Creating an event controller

- [`init(primaryPlayer:)`](avplayerinterstitialeventcontroller/init(primaryplayer_)~758f18.md) — Creates an event controller with a player item.

### Configuring the event schedule

- [`events`](avplayerinterstitialeventcontroller/events.md) — The current schedule of interstitial events.
- [`cancelCurrentEvent(withResumptionOffset:)`](avplayerinterstitialeventcontroller/cancelcurrentevent(withresumptionoffset_)~e08a54.md) — Cancels the playback of all currently playing and scheduled interstitial events, and resumes playback of primary content.
- [`skipCurrentEvent()`](avplayerinterstitialeventcontroller/skipcurrentevent().md) — Causes the playback of the currently playing interstital event to be abandoned.

### Accessing strings

- [`localizedStringsBundle`](avplayerinterstitialeventcontroller/localizedstringsbundle.md) — The bundle that contains the localized strings to be used by the AVPlayerInterstitialEventController.
- [`localizedStringsTableName`](avplayerinterstitialeventcontroller/localizedstringstablename.md) — The name of the table in the bundle that contains the localized strings to be used by the AVPlayerInterstitialEventController.

## Relationships

### Inherits From

- [`AVPlayerInterstitialEventMonitor`](avplayerinterstitialeventmonitor.md) — An object that monitors the scheduling and progress of interstitial events.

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
- [`AVPlayerInterstitialEventMonitor`](avplayerinterstitialeventmonitor.md) — An object that monitors the scheduling and progress of interstitial events.
- [`AVPlayerInterstitialEventMonitorScheduleRequestErrorKey`](avplayerinterstitialeventmonitorschedulerequesterrorkey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSError. Absent if the request succeeded
- [`AVPlayerInterstitialEventMonitorScheduleRequestIdentifierKey`](avplayerinterstitialeventmonitorschedulerequestidentifierkey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSString.
- [`AVPlayerInterstitialEventMonitorScheduleRequestResponseKey`](avplayerinterstitialeventmonitorschedulerequestresponsekey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSData. Absent if the request failed.
- [`AVPlayerItemIntegratedTimeline`](avplayeritemintegratedtimeline.md) — An object that models the timeline and playback sequence of a primary player item and scheduled interstitial events.
