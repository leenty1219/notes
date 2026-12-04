---
title: "TargetContentProvidingIntent"
path: /documentation/appintents/targetcontentprovidingintent
url: https://developer.apple.com/documentation/appintents/targetcontentprovidingintent
kind: protocol
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# TargetContentProvidingIntent

*Protocol*

An interface that provides a custom content identifier for an app intent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
protocol TargetContentProvidingIntent : AppIntent
```

## Mentioned in

- [Directing app intents to your app’s scenes](directing-app-intents-to-your-apps-scenes.md)
- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md)

## Overview

In a SwiftUI app, adopt this protocol in an app intent that affects the contents of your app’s interface. The protocol provides an identifier string that you use to describe the app intent to your app. When the system launches your app, it looks for a scene that indicates it handles the specified identifier. If you’re implementing a UIKit app, use the [`UISceneAppIntent`](uisceneappintent.md) protocol to achieve the same behavior.

For more information about how to use app intents to configure your app’s interface, see [Directing app intents to your app’s scenes](directing-app-intents-to-your-apps-scenes.md).

## Topics

### Getting the target content identifier

- [`contentIdentifier`](targetcontentprovidingintent/contentidentifier.md) — A custom string your app uses to identify the app intent.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`UISceneAppIntent`](uisceneappintent.md) — An interface you use to direct an app intent to a specific scene in your UIKit app.

## See Also

### Scene support

- [Directing app intents to your app’s scenes](directing-app-intents-to-your-apps-scenes.md) — Direct app intents to a specific SwiftUI or UIKit scene and use the app intent to configure the content of the scene.
- [`UISceneAppIntent`](uisceneappintent.md) — An interface you use to direct an app intent to a specific scene in your UIKit app.
- [`AppIntentSceneDelegate`](appintentscenedelegate.md) — The interface a UIKit scene delegate uses to receive an app intent and configure the scene’s views.
