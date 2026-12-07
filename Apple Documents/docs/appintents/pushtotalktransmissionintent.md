---
title: "PushToTalkTransmissionIntent"
path: /documentation/appintents/pushtotalktransmissionintent
url: https://developer.apple.com/documentation/appintents/pushtotalktransmissionintent
kind: protocol
module: App Intents
platforms: "iOS 17.4+, iPadOS 17.4+, visionOS"
---

# PushToTalkTransmissionIntent

*Protocol*

An intent that begins or ends an audio transmission with the Push to Talk framework.

**Availability:** iOS 17.4+, iPadOS 17.4+, visionOS

```swift
protocol PushToTalkTransmissionIntent : SystemIntent
```

## Overview

Create an app intent that confirms to this protocol to manually start or end an audio transmission that uses the Push to Talk framework. For additional information about transmitting audio with the Push to Talk framework, see [`Push to Talk`](../pushtotalk.md).

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Communication actions

- [`ProgressReportingIntent`](progressreportingintent.md) — An intent that reports progress to the system during its execution
- [`ShowInAppSearchResultsIntent`](showinappsearchresultsintent.md) — An app intent that displays a set of search results in the app’s interface.
