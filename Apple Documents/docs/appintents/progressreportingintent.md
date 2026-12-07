---
title: "ProgressReportingIntent"
path: /documentation/appintents/progressreportingintent
url: https://developer.apple.com/documentation/appintents/progressreportingintent
kind: protocol
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# ProgressReportingIntent

*Protocol*

An intent that reports progress to the system during its execution

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
protocol ProgressReportingIntent : AppIntent
```

## Topics

### Instance Properties

- [`progress`](progressreportingintent/progress.md) — An object representing the progress of the intent’s action.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`LongRunningIntent`](longrunningintent.md) — An interface you use to extend the background execution time of an app intent that performs a long-running task.

## See Also

### Communication actions

- [`PushToTalkTransmissionIntent`](pushtotalktransmissionintent.md) — An intent that begins or ends an audio transmission with the Push to Talk framework.
- [`ShowInAppSearchResultsIntent`](showinappsearchresultsintent.md) — An app intent that displays a set of search results in the app’s interface.
