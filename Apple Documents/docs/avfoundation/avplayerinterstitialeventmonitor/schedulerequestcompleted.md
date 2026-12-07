---
title: "AVPlayerInterstitialEventMonitor.ScheduleRequestCompleted"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/schedulerequestcompleted
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/schedulerequestcompleted
kind: struct
module: AVFoundation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# AVPlayerInterstitialEventMonitor.ScheduleRequestCompleted

*Structure*

A NotificationCenter AsyncMessage that is sent when a daterange-schedule request completes

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
struct ScheduleRequestCompleted
```

## Parameters

- `scheduleIdentifier`: The ID attribute of the daterange-schedule
- `result`: On success, the serialized JSON Data from the schedule response

## Topics

### Inspecting the completion

- [`scheduleIdentifier`](schedulerequestcompleted/scheduleidentifier.md)
- [`result`](schedulerequestcompleted/result.md)

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
