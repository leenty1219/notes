---
title: "refresh()"
path: /documentation/eventkit/ekevent/refresh()
url: https://developer.apple.com/documentation/eventkit/ekevent/refresh()
kind: method
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# refresh()

*Instance Method*

Updates the event’s data with the current information in the Calendar database.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func refresh() -> Bool
```

## Return Value

If the event was successfully refreshed, [`true`](../../swift/true.md); otherwise, [`false`](../../swift/false.md).

## Discussion

You should call this method only on events that your application is editing, and only when your application receives the [`EKEventStoreChangedNotification`](../ekeventstorechangednotification.md) notification. If this method returns [`false`](../../swift/false.md), the event has been deleted or otherwise invalidated, and you should not continue to use it.

This method does not replace the values of any properties that you have modified.
