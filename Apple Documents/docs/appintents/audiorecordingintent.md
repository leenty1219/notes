---
title: "AudioRecordingIntent"
path: /documentation/appintents/audiorecordingintent
url: https://developer.apple.com/documentation/appintents/audiorecordingintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AudioRecordingIntent

*Protocol*

An app intent that starts, stops or otherwise modifies audio recording state.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol AudioRecordingIntent : SystemIntent
```

## Overview

Adopt this protocol to create an app intent for audio recording functionality and tell the system that your app records audio. As a result of this intent, the system displays an audio recording indicator.

> **Important**
>
> In iOS, iPadOS, and watchOS, When you adopt the `AudioRecordingIntent` protocol, you must start a Live Activity when you begin the audio recording and keep it active as long as you record audio. If you don’t start a Live Activity, the audio recording stops.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Media actions

- [`AudioPlaybackIntent`](audioplaybackintent.md) — An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes.
- [`CameraCaptureIntent`](cameracaptureintent.md) — Designates intent that will launch an activity that uses device’s camera to capture photos or videos. Marking your intent with this protocol makes it available as a possible action for Camera quick action.
- [`PlayVideoIntent`](playvideointent.md) — An intent that looks for videos based on a search term, then plays the content.
- [`VideoCategory`](videocategory.md)
