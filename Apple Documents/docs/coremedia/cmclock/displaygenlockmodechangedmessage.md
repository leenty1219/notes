---
title: "CMClock.DisplayGenlockModeChangedMessage"
path: /documentation/coremedia/cmclock/displaygenlockmodechangedmessage
url: https://developer.apple.com/documentation/coremedia/cmclock/displaygenlockmodechangedmessage
kind: struct
module: Core Media
platforms: "Mac Catalyst 27.0+, macOS 27.0+"
---

# CMClock.DisplayGenlockModeChangedMessage

*Structure*

A message delivered when the display mode changes from genlock to non-genlock or vice versa.

**Availability:** Mac Catalyst 27.0+, macOS 27.0+

```swift
struct DisplayGenlockModeChangedMessage
```

## Topics

### Instance Properties

- [`isAnyDisplaySynchronizedToLockedGenlockSignal`](displaygenlockmodechangedmessage/isanydisplaysynchronizedtolockedgenlocksignal.md) — Indicates whether at least one display is synchronized to a locked external genlock signal.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../../foundation/notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
