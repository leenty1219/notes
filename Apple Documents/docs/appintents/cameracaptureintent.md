---
title: "CameraCaptureIntent"
path: /documentation/appintents/cameracaptureintent
url: https://developer.apple.com/documentation/appintents/cameracaptureintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+"
---

# CameraCaptureIntent

*Protocol*

Designates intent that will launch an activity that uses device’s camera to capture photos or videos. Marking your intent with this protocol makes it available as a possible action for Camera quick action.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+

```swift
protocol CameraCaptureIntent : SystemIntent
```

## Topics

### Associated Types

- [`AppContext`](cameracaptureintent/appcontext-swift.associatedtype.md) — Container type used for storing and retrieving app specific information that can be accessed whenever (and wherever) this intent gets run

### Type Properties

- [`appContext`](cameracaptureintent/appcontext-swift.type.property.md) — An app context that an app can use to pass necessary information to the sandboxed capture extension. The system will retrieve this app context when necessary and inject it for use during

### Type Methods

- [`updateAppContext(_:)`](cameracaptureintent/updateappcontext(__)~f1439c.md) — Whenever the in-app context for this intent changes any process containing this intent can call this method to provide updated state to the system.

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
- [`PlayVideoIntent`](playvideointent.md) — An intent that looks for videos based on a search term, then plays the content.
- [`VideoCategory`](videocategory.md)
