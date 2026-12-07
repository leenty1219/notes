---
title: "OpenURLIntent"
path: /documentation/appintents/openurlintent
url: https://developer.apple.com/documentation/appintents/openurlintent
kind: struct
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# OpenURLIntent

*Structure*

An app intent that opens one of your universal links and displays its contents.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct OpenURLIntent
```

## Overview

This app intent uses your app’s existing universal link support to open the specified URL. Universal links are a stable and consistent way to refer to the same content in your app or website. Apps that support universal links can return this type as the result of another app intent’s [`perform()`](appintent/perform().md) method to display specific content. You can also place the app intent on a button in an interactive widget or Live Activity. When the app intent runs, the system sends the URL to your app’s URL handling code so you can open the referenced content.

The system automatically brings your app to the foreground to run an app intent of this type. If your app intent adopts the [`TargetContentProvidingIntent`](targetcontentprovidingintent.md) or [`UISceneAppIntent`](uisceneappintent.md) protocol, the system directs the app intent to one of your app’s scenes first so you can configure the scene’s views. If your app intent type doesn’t support these protocols, use the [`perform()`](appintent/perform().md) method to update your app’s interface.

For information about how to adopt universal links in your app, see [Allowing apps and websites to link to your content](../xcode/allowing-apps-and-websites-to-link-to-your-content.md).

## Topics

### Initializers

- [`init(_:)`](openurlintent/init(__)~00a2b9.md) — Configures the app intent with the provided URL.
- [`init(urlRepresentable:)`](openurlintent/init(urlrepresentable_)-53fa0~d8bdf3.md) — Configures the app intent using an app enum with a URL representation.
- [`init(urlRepresentable:)`](openurlintent/init(urlrepresentable_)-8r4bl~001c38.md) — Configures the app intent using an app entity with a URL representation.

### Instance Properties

- [`$url`](openurlintent/$url.md)
- [`url`](openurlintent/url.md) — The universal link you use to locate your app’s content.

## Relationships

### Conforms To

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.
- [`URLRepresentableIntent`](urlrepresentableintent.md) — An interface you add to an app intent type so the system can handle it like a universal link.

## See Also

### Common actions

- [`OpenIntent`](openintent.md) — An app intent that opens and displays a specific item in your app’s interface.
- [`SetValueIntent`](setvalueintent.md) — An intent that contains a value which can be set.
- [`DeleteIntent`](deleteintent.md) — Delete the associated entity(s).
- [`DeprecatedAppIntent`](deprecatedappintent.md) — An app intent that marks an action as deprecated and informs people which action to use instead.
