---
title: "LiveActivityIntent"
path: /documentation/appintents/liveactivityintent
url: https://developer.apple.com/documentation/appintents/liveactivityintent
kind: protocol
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS"
---

# LiveActivityIntent

*Protocol*

An intent that starts, pauses, or otherwise modifies a Live Activity when it runs.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS

```swift
protocol LiveActivityIntent : SystemIntent
```

## Mentioned in

- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md)

## Overview

To gain permission for starting Live Activities, conform to this protocol. In general, your app needs to be in the foreground to start a Live Activity. However, you can use a `LiveActivityIntent` and start the Live Activity in its [`perform()`](appintent/perform().md) method. When the system performs the intent, the system launches your app process without opening the app, performs the intent, and starts the Live Activity. For example, people might place a control in Control Center that performs a `LiveActivityIntent` and starts the activity without opening your app. For more information about app intents, refer to [`App Intents`](../appintents.md) and [Getting started with the App Intents framework](getting-started-with-the-app-intents-framework.md).

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Live Activities

- [Live Activities](../widgetkit/liveactivities-collection.md) — Let people track updates from your app with Live Activities.
- [`ActivityKit`](../activitykit.md) — Share live updates from your app as Live Activities on iPhone, iPad, Apple Watch, and the Mac.
