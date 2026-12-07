---
title: "EKEventEditViewDelegate"
path: /documentation/eventkitui/ekeventeditviewdelegate
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewdelegate
kind: protocol
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# EKEventEditViewDelegate

*Protocol*

A notification sent to the delegate when the user finishes editing an event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
protocol EKEventEditViewDelegate : NSObjectProtocol
```

## Overview

Delegates of an [`EKEventEditViewController`](ekeventeditviewcontroller.md) object conform to this protocol. Use `EKEventEditViewController` to allow the user to either create an event or edit an existing event. To be notified when the user finishes editing the event, set the delegate to an object conforming to this protocol.

## Topics

### Getting the Default Calendar

- [`eventEditViewControllerDefaultCalendar(forNewEvents:)`](ekeventeditviewdelegate/eventeditviewcontrollerdefaultcalendar(fornewevents_)~31b65f.md) — The default calendar to use when creating new events.

### Finishing an Edit

- [`eventEditViewController(_:didCompleteWith:)`](ekeventeditviewdelegate/eventeditviewcontroller(__didcompletewith_)~6df989.md) — Invoked when the user finishes editing an event.
- [`EKEventEditViewAction`](ekeventeditviewaction.md) — The action taken by the user after editing an event.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Managing the Event Editing Interface

- [`editViewDelegate`](ekeventeditviewcontroller/editviewdelegate.md) — The delegate to notify when editing an event.
