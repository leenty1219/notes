---
title: "AVAudioUnitComponentManager.RegistrationsChangedMessage"
path: /documentation/avfaudio/avaudiounitcomponentmanager/registrationschangedmessage
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponentmanager/registrationschangedmessage
kind: struct
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAudioUnitComponentManager.RegistrationsChangedMessage

*Structure*

Type-safe notification message for audio unit component registration changes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
struct RegistrationsChangedMessage
```

## Overview

This notification is posted when the system’s audio component registrations have changed, such as when audio units are installed or removed. The notification object is the shared `AVAudioUnitComponentManager` instance.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Observing registration changes

- [`registrationsChangedNotification`](registrationschangednotification.md) — A notification the component manager generates when it updates its list of components.
