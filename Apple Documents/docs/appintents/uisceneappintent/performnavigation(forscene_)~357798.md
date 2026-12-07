---
title: "performNavigation(forScene:)"
path: /documentation/appintents/uisceneappintent/performnavigation(forscene:)
url: https://developer.apple.com/documentation/appintents/uisceneappintent/performnavigation(forscene:)
kind: method
module: AppIntents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# performNavigation(forScene:)

*Instance Method*

Tells the app intent that the system is about to show the specified scene.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func performNavigation(forScene scene: UIScene)
```

## Parameters

- `scene`: The scene the system displays when the app runs in the foreground.

## Mentioned in

- [Directing app intents to your app’s scenes](../directing-app-intents-to-your-apps-scenes.md)

## Discussion

If the delegate for `scene` doesn’t implement the [`scene(_:willPerformAppIntent:)`](../appintentscenedelegate/scene(__willperformappintent_)~736013.md) method of the [`AppIntentSceneDelegate`](../appintentscenedelegate.md) protocol, the system calls this method before running the app intent. Use this method to perform any scene-related tasks before the system brings the scene to the foreground. For example, you might use this method to configure the views of the scene with the app intent’s content. The system calls this method before calling the app intent’s [`perform()`](../appintent/perform().md) method.

If you don’t implement this method in your app intent type, the default implementation does nothing.

## Default Implementations

### UISceneAppIntent Implementations

- [`performNavigation(forScene:)`](performnavigation(forscene_)-7qecn~222ac2.md) — Tells the app intent that the system is about to show the specified scene.
