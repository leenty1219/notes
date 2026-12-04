---
title: "EKEventStore.EventStoreChanged"
path: /documentation/eventkit/ekeventstore/eventstorechanged
url: https://developer.apple.com/documentation/eventkit/ekeventstore/eventstorechanged
kind: struct
module: EventKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# EKEventStore.EventStoreChanged

*Structure*

A notification posted when changes are made to the Calendar or Reminders database.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct EventStoreChanged
```

## Overview

Let observation = NotificationCenter.default.addObserver(of: eventStore, for: .changed) { message in … }

## Topics

### Initializers

- [`init()`](eventstorechanged/init().md)

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../../foundation/notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
