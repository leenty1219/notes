---
title: "SystemIntent"
path: /documentation/appintents/systemintent
url: https://developer.apple.com/documentation/appintents/systemintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SystemIntent

*Protocol*

Designates intent types provided by App Intents.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol SystemIntent : AppIntent
```

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`AudioPlaybackIntent`](audioplaybackintent.md) — An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes.
- [`AudioRecordingIntent`](audiorecordingintent.md) — An app intent that starts, stops or otherwise modifies audio recording state.
- [`AudioStartingIntent`](audiostartingintent.md) — An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes. *(deprecated)*
- [`CameraCaptureIntent`](cameracaptureintent.md) — Designates intent that will launch an activity that uses device’s camera to capture photos or videos. Marking your intent with this protocol makes it available as a possible action for Camera quick action.
- [`DeleteIntent`](deleteintent.md) — Delete the associated entity(s).
- [`LiveActivityIntent`](liveactivityintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity when it runs.
- [`LiveActivityStartingIntent`](liveactivitystartingintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity. *(deprecated)*
- [`OpenIntent`](openintent.md) — An app intent that opens and displays a specific item in your app’s interface.
- [`PauseWorkoutIntent`](pauseworkoutintent.md) — An App Intent that lets someone pause your app’s current workout session.
- [`PlayVideoIntent`](playvideointent.md) — An intent that looks for videos based on a search term, then plays the content.
- [`PushToTalkTransmissionIntent`](pushtotalktransmissionintent.md) — An intent that begins or ends an audio transmission with the Push to Talk framework.
- [`ResumeWorkoutIntent`](resumeworkoutintent.md) — An App Intent that lets someone resume your app’s paused workout session.
- [`ShowInAppSearchResultsIntent`](showinappsearchresultsintent.md) — An app intent that displays a set of search results in the app’s interface.
- [`StartDiveIntent`](startdiveintent.md) — An App Intent that lets people start a dive session when they press the Action button on Apple Watch Ultra.
- [`StartWorkoutIntent`](startworkoutintent.md) — An App Intent for starting a workout.
- [`UndoableIntent`](undoableintent.md) — An interface you use to register undoable actions in your app intent code.

### Conforming Types

- [`OpenURLIntent`](openurlintent.md) — An app intent that opens one of your universal links and displays its contents.
- [`RunSystemShortcutIntent`](runsystemshortcutintent.md) — An app intent you use in widgets to open another app or perform an App Shortcut, custom shortcut, or system action.
