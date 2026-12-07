---
title: "PlayVideoIntent"
path: /documentation/appintents/playvideointent
url: https://developer.apple.com/documentation/appintents/playvideointent
kind: protocol
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS"
---

# PlayVideoIntent

*Protocol*

An intent that looks for videos based on a search term, then plays the content.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS

```swift
protocol PlayVideoIntent : SystemIntent
```

## Mentioned in

- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md)

## Topics

### Instance Properties

- [`term`](playvideointent/term.md) — The search term requested by the user.

### Type Properties

- [`supportedCategories`](playvideointent/supportedcategories.md) — The list of video categories that the app supports through this intent.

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
- [`AudioRecordingIntent`](audiorecordingintent.md) — An app intent that starts, stops or otherwise modifies audio recording state.
- [`CameraCaptureIntent`](cameracaptureintent.md) — Designates intent that will launch an activity that uses device’s camera to capture photos or videos. Marking your intent with this protocol makes it available as a possible action for Camera quick action.
- [`VideoCategory`](videocategory.md)
