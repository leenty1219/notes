---
title: "AVAudioUnitComponent.TagsDidChangeMessage"
path: /documentation/avfaudio/avaudiounitcomponent/tagsdidchangemessage
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponent/tagsdidchangemessage
kind: struct
module: AVFAudio
platforms: "macOS 27.0+"
---

# AVAudioUnitComponent.TagsDidChangeMessage

*Structure*

Type-safe notification message for audio unit component tag changes.

**Availability:** macOS 27.0+

```swift
struct TagsDidChangeMessage
```

## Overview

This notification is posted when the user tags of an audio unit component are modified. The notification object is the `AVAudioUnitComponent` whose tags changed.

> **Note**
>
> User tags are only supported on macOS.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting Audio Unit component tags

- [`iconURL`](iconurl.md) — The URL of an icon that represents the audio unit component.
- [`icon`](icon.md) — An icon that represents the component.
- [`localizedTypeName`](localizedtypename.md) — The localized type name of the component.
- [`allTagNames`](alltagnames.md) — An array of tag names for the audio unit component.
- [`userTagNames`](usertagnames.md) — An array of tags the user creates.
