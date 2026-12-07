---
title: "activityUpdatedForAlert(_:)"
path: /documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler/activityupdatedforalert(_:)
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler/activityupdatedforalert(_:)
kind: method
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# activityUpdatedForAlert(_:)

*Instance Method*

Provides an updated Live Activity and requests confirmation that the accessory displayed an alert.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
func activityUpdatedForAlert(_ activity: AccessoryLiveActivity) -> Bool
```

## Parameters

- `activity`: An updated Live Activity that includes alert content.

## Return Value

`true` if the accessory successfully displayed an alert for this update, `false` otherwise.

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](../../receiving-live-activities-on-an-accessory.md)

## Overview

Use this callback method to keep the accessory’s display in sync with the current state of the Live Activity, display an included alert, and coordinate alerts across devices. Parse the activity’s details, select the information to display on your accessory, and convert it to data for transmission. Then, send the data to your accessory using the Live Activity’s corresponding [`LiveActivityForwarding.Session`](../session.md) and its `LiveActivityForwarding/Session/send(message:)` method.

If the activity’s [`state`](../../accessoryliveactivity/state.md) property equals [`ActivityState.dismissed`](../../../activitykit/activitystate/dismissed.md), remove the Live Activity from the accessory’s display.

> **Important**
>
> The system uses the return value to coordinate alert behavior across devices and may suppress an alert on a paired iPhone. Make sure your return value is accurate to avoid someone missing an important Live Activity update.

## See Also

### Receiving Live Activity updates

- [`activityUpdated(_:)`](activityupdated(__)~08806b.md) — Provides an updated Live Activity.
