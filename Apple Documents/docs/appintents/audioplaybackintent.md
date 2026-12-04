---
title: "AudioPlaybackIntent"
path: /documentation/appintents/audioplaybackintent
url: https://developer.apple.com/documentation/appintents/audioplaybackintent
kind: protocol
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# AudioPlaybackIntent

*Protocol*

An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
protocol AudioPlaybackIntent : SystemIntent
```

## Overview

Adopt this protocol to indicate to the system that your App Intent plays audio. The system can then avoid dialogue or other experiences that might interrupt that audio.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Media actions

- [`AudioRecordingIntent`](audiorecordingintent.md) — An app intent that starts, stops or otherwise modifies audio recording state.
- [`CameraCaptureIntent`](cameracaptureintent.md) — Designates intent that will launch an activity that uses device’s camera to capture photos or videos. Marking your intent with this protocol makes it available as a possible action for Camera quick action.
- [`PlayVideoIntent`](playvideointent.md) — An intent that looks for videos based on a search term, then plays the content.
- [`VideoCategory`](videocategory.md)
