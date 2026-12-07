---
title: "AVPlayerInterstitialEventMonitor"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVPlayerInterstitialEventMonitor

*Class*

An object that monitors the scheduling and progress of interstitial events.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class AVPlayerInterstitialEventMonitor
```

## Overview

This object monitors interstitial events that exist within the content of the primary items, such as events defined by an HLS media playlist, and also events managed by an [`AVPlayerInterstitialEventController`](avplayerinterstitialeventcontroller.md) object. You can access the schedule of interstitial events through the [`events`](avplayerinterstitialeventmonitor/events.md) property.

When it’s time to present an interstitial event, the system suspends playback of the primary item and changes its player’s [`timeControlStatus`](avplayer/timecontrolstatus-swift.property.md) to [`AVPlayer.TimeControlStatus.waitingToPlayAtSpecifiedRate`](avplayer/timecontrolstatus-swift.enum/waitingtoplayatspecifiedrate.md) with a [`reasonForWaitingToPlay`](avplayer/reasonforwaitingtoplay.md) value of [`interstitialEvent`](avplayer/waitingreason/interstitialevent.md). When the system suspends primary playback, it creates player items based on the event’s [`templateItems`](avplayerinterstitialevent/templateitems.md) to play interstitial content. The interstitial player temporarily assumes the primary player’s output configuration, such as routing its visual output to player layers that reference the primary player. After the interstitial player finishes playback, or its current item otherwise becomes `nil`, playback of primary content resumes.

## Topics

### Creating a monitor

- [`init(primaryPlayer:)`](avplayerinterstitialeventmonitor/init(primaryplayer_)~758f18.md) — Creates an observer with a player item.

### Monitoring the current event

- [`currentEvent`](avplayerinterstitialeventmonitor/currentevent.md) — The current interstitial event.
- [`currentEventDidChangeNotification`](avplayerinterstitialeventmonitor/currenteventdidchangenotification.md) — A notification the system posts when the monitor’s current interstitial event changes.

### Monitoring the event schedule

- [`events`](avplayerinterstitialeventmonitor/events.md) — The schedule of interstitial events.
- [`eventsDidChangeNotification`](avplayerinterstitialeventmonitor/eventsdidchangenotification.md) — A notification the system posts when the monitor’s schedule of interstitial events changes.
- [`interstitialEventWasUnscheduledNotification`](avplayerinterstitialeventmonitor/interstitialeventwasunschedulednotification.md) — A notification that is posted whenever an AVPlayerInterstitialEvent with loaded assets was unscheduled prior to playing.
- [`interstitialEventWasUnscheduledEventKey`](avplayerinterstitialeventmonitor/interstitialeventwasunscheduledeventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that was unscheduled in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventWasUnscheduledNotification.
- [`interstitialEventWasUnscheduledErrorKey`](avplayerinterstitialeventmonitor/interstitialeventwasunschedulederrorkey.md) — The dictionary key to indicate whether the event that was unscheduled was due to an error.
- [`interstitialEventDidFinishNotification`](avplayerinterstitialeventmonitor/interstitialeventdidfinishnotification.md) — A notification that is posted whenever an AVPlayerInterstitialEvent finished playing.
- [`interstitialEventDidFinishEventKey`](avplayerinterstitialeventmonitor/interstitialeventdidfinisheventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that finished playing in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.
- [`interstitialEventDidFinishPlayoutTimeKey`](avplayerinterstitialeventmonitor/interstitialeventdidfinishplayouttimekey.md) — The dictionary key for the playout time of the event that finished playing in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.
- [`interstitialEventDidFinishDidPlayEntireEventKey`](avplayerinterstitialeventmonitor/interstitialeventdidfinishdidplayentireeventkey.md) — The dictionary key to indicate whether the event that finished playing was fully played out in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.

### Monitoring the asset list response

- [`assetListResponseStatusDidChangeNotification`](avplayerinterstitialeventmonitor/assetlistresponsestatusdidchangenotification.md) — A notification the system posts when the status of an interstitial event’s asset list response changes.
- [`AVPlayerInterstitialEventAssetListResponseStatus`](avplayerinterstitialeventassetlistresponsestatus.md) — Constants that describe the status of the asset list response for an interstitial event.

### Monitoring skipping

- [`currentEventSkippableStateDidChangeNotification`](avplayerinterstitialeventmonitor/currenteventskippablestatedidchangenotification.md) — A notification that’s posted whenever the currentEventSkippableState of an AVPlayerInterstitialEventMonitor changes.
- [`currentEventSkippableStateDidChangeEventKey`](avplayerinterstitialeventmonitor/currenteventskippablestatedidchangeeventkey.md) — The dictionary key for the AVPlayerInterstitial event that had its skippable event state changed in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippableStateDidChangeNotification.
- [`currentEventSkippableStateDidChangeStateKey`](avplayerinterstitialeventmonitor/currenteventskippablestatedidchangestatekey.md) — The dictionary key for the skippable event state in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippableStateDidChangeNotification.
- [`currentEventSkippableStateDidChangeSkipControlLabelKey`](avplayerinterstitialeventmonitor/currenteventskippablestatedidchangeskipcontrollabelkey.md) — The dictionary key for the skip label of the event in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippableStateDidChangeNotification.
- [`currentEventSkippedNotification`](avplayerinterstitialeventmonitor/currenteventskippednotification.md) — A notification that’s posted whenever an event was skipped via skip control.
- [`currentEventSkippedEventKey`](avplayerinterstitialeventmonitor/currenteventskippedeventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that was skipped in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippedNotification.
- [`currentEventSkipControlLabel`](avplayerinterstitialeventmonitor/currenteventskipcontrollabel.md) — The skip control label for the currentEvent.
- [`currentEventSkippableState`](avplayerinterstitialeventmonitor/currenteventskippablestate.md) — The skippable event state for the currentEvent.

### Accessing the players

- [`primaryPlayer`](avplayerinterstitialeventmonitor/primaryplayer.md) — An object that plays primary content.
- [`interstitialPlayer`](avplayerinterstitialeventmonitor/interstitialplayer.md) — An object that plays interstitial content.

### Structures

- [`AVPlayerInterstitialEventMonitor.ScheduleRequestCompleted`](avplayerinterstitialeventmonitor/schedulerequestcompleted.md) — A NotificationCenter AsyncMessage that is sent when a daterange-schedule request completes

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVPlayerInterstitialEventController`](avplayerinterstitialeventcontroller.md) — An object that schedules interstitial events for items played by the primary player.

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
- [`AVPlayerInterstitialEventMonitorScheduleRequestErrorKey`](avplayerinterstitialeventmonitorschedulerequesterrorkey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSError. Absent if the request succeeded
- [`AVPlayerInterstitialEventMonitorScheduleRequestIdentifierKey`](avplayerinterstitialeventmonitorschedulerequestidentifierkey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSString.
- [`AVPlayerInterstitialEventMonitorScheduleRequestResponseKey`](avplayerinterstitialeventmonitorschedulerequestresponsekey.md) — userInfo dictionary key for the AVPlayerInterstitialEventMonitorScheduleRequestCompletedNotification. Value is NSData. Absent if the request failed.
- [`AVPlayerItemIntegratedTimeline`](avplayeritemintegratedtimeline.md) — An object that models the timeline and playback sequence of a primary player item and scheduled interstitial events.
