---
title: "activityUpdated(_:)"
path: /documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler/activityupdated(_:)
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler/activityupdated(_:)
kind: method
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# activityUpdated(_:)

*Instance Method*

Provides an updated Live Activity.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
func activityUpdated(_ activity: AccessoryLiveActivity)
```

## Parameters

- `activity`: The updated Live Activity.

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](../../receiving-live-activities-on-an-accessory.md)

## Overview

Use this callback method to keep the accessory’s display in sync with the current state of the Live Activity. Parse the activity’s details, select the information to display on your accessory, and convert it to data for transmission. Then, send the data to your accessory using the Live Activity’s corresponding [`LiveActivityForwarding.Session`](../session.md) and its `LiveActivityForwarding/Session/send(message:)` method.

If the activity’s [`state`](../../accessoryliveactivity/state.md) property equals [`ActivityState.dismissed`](../../../activitykit/activitystate/dismissed.md), remove the Live Activity from the accessory’s display.

## See Also

### Receiving Live Activity updates

- [`activityUpdatedForAlert(_:)`](activityupdatedforalert(__)~d0f344.md) — Provides an updated Live Activity and requests confirmation that the accessory displayed an alert.
