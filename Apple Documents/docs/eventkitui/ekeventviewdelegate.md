---
title: "EKEventViewDelegate"
path: /documentation/eventkitui/ekeventviewdelegate
url: https://developer.apple.com/documentation/eventkitui/ekeventviewdelegate
kind: protocol
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# EKEventViewDelegate

*Protocol*

Delegates used to display details for calendar events.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
protocol EKEventViewDelegate : NSObjectProtocol
```

## Overview

Delegates of an [`EKEventViewController`](ekeventviewcontroller.md) object conform to this protocol. Notifies the event view controller’s delegate when closing the event view controller. It is your responsibility to close the event view controller and perform any additional tasks within this protocol’s method.

## Topics

### Responding to the Interface’s Dismissal

- [`EKEventViewAction`](ekeventviewaction.md) — Describes the action taken to close the event view controller.
- [`eventViewController(_:didCompleteWith:)`](ekeventviewdelegate/eventviewcontroller(__didcompletewith_)~c3b6ae.md) — Invoked when closing the event view controller.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Dismissing the Event Interface

- [`delegate`](ekeventviewcontroller/delegate.md) — The event view controller’s delegate.
