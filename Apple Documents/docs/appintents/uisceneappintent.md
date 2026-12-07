---
title: "UISceneAppIntent"
path: /documentation/appintents/uisceneappintent
url: https://developer.apple.com/documentation/appintents/uisceneappintent
kind: protocol
module: AppIntents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# UISceneAppIntent

*Protocol*

An interface you use to direct an app intent to a specific scene in your UIKit app.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
protocol UISceneAppIntent : TargetContentProvidingIntent
```

## Mentioned in

- [Directing app intents to your app’s scenes](directing-app-intents-to-your-apps-scenes.md)
- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md)

## Overview

In a UIKit app, adopt this protocol in an app intent that causes the system to launch your app in the foreground. For example, include this protocol in an app intent that also supports the [`OpenIntent`](openintent.md) protocol. The `UISceneAppIntent` protocol tells the system to deliver the app intent to one of your app’s scenes before calling the app intent’s [`perform()`](appintent/perform().md) method. In your scene code, use the app intent to configure views and prepare your app’s interface for the app intent.

In addition to adopting this protocol in your app intent, update your scene’s delegate to support the [`AppIntentSceneDelegate`](appintentscenedelegate.md) protocol. When your app receives an app intent, the system directs it to the scene that indicates its support for the specified app intent. If your scene delegate doesn’t implement the [`AppIntentSceneDelegate`](appintentscenedelegate.md) protocol, the system calls the [`performNavigation(forScene:)`](uisceneappintent/performnavigation(forscene_)~357798.md) method of this protocol in your app intent instead. You can use that method to configure the scene from your app intent code instead of your scene delegate.

For more information about how to use app intents to configure your app’s interface, see [Directing app intents to your app’s scenes](directing-app-intents-to-your-apps-scenes.md).

## Topics

### Getting the UIKit scene

- [`uiScene`](uisceneappintent/uiscene.md) — The scene that is handling the app intent.

### Updating the app’s interface

- [`performNavigation(forScene:)`](uisceneappintent/performnavigation(forscene_)~357798.md) — Tells the app intent that the system is about to show the specified scene.

### Default Implementations

- [TargetContentProvidingIntent Implementations](uisceneappintent/targetcontentprovidingintent-implementations.md)

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TargetContentProvidingIntent`](targetcontentprovidingintent.md) — An interface that provides a custom content identifier for an app intent.

## See Also

### Scene support

- [Directing app intents to your app’s scenes](directing-app-intents-to-your-apps-scenes.md) — Direct app intents to a specific SwiftUI or UIKit scene and use the app intent to configure the content of the scene.
- [`TargetContentProvidingIntent`](targetcontentprovidingintent.md) — An interface that provides a custom content identifier for an app intent.
- [`AppIntentSceneDelegate`](appintentscenedelegate.md) — The interface a UIKit scene delegate uses to receive an app intent and configure the scene’s views.
