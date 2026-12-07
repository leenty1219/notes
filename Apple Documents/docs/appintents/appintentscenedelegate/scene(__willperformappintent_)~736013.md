---
title: "scene(_:willPerformAppIntent:)"
path: /documentation/appintents/appintentscenedelegate/scene(_:willperformappintent:)
url: https://developer.apple.com/documentation/appintents/appintentscenedelegate/scene(_:willperformappintent:)
kind: method
module: AppIntents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# scene(_:willPerformAppIntent:)

*Instance Method*

Tells the scene delegate to prepare the scene for the specified app intent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func scene(_ scene: UIScene, willPerformAppIntent appIntent: any UISceneAppIntent)
```

## Parameters

- `scene`: The scene that receives the app intent.
- `appIntent`: The app intent that the system is about to perform.

## Mentioned in

- [Directing app intents to your app’s scenes](../directing-app-intents-to-your-apps-scenes.md)

## Discussion

Implement this method in your scene delegate and use it to incorporate the specified app intent into the scene. For example, you might change the views of your scene to display an entity that the app intent contains. The system calls the app intent’s [`perform()`](../appintent/perform().md) method after this method returns.

If you don’t implement this method in your scene delegate, the system calls the [`performNavigation(forScene:)`](../uisceneappintent/performnavigation(forscene_)~357798.md) method of the app intent to configure the scene instead.
