---
title: "contentIdentifier"
path: /documentation/appintents/targetcontentprovidingintent/contentidentifier
url: https://developer.apple.com/documentation/appintents/targetcontentprovidingintent/contentidentifier
kind: property
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# contentIdentifier

*Instance Property*

A custom string your app uses to identify the app intent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var contentIdentifier: String { get }
```

## Mentioned in

- [Directing app intents to your app’s scenes](../directing-app-intents-to-your-apps-scenes.md)

## Discussion

The protocol provides a default implementation of this property and sets its value to the name of the app intent type. You can also reimplement this property to provide a custom value for your app intent.

## Default Implementations

### TargetContentProvidingIntent Implementations

- [`contentIdentifier`](contentidentifier-4cvg3.md) — A custom string your app uses to identify the app intent.
- [`contentIdentifier`](contentidentifier-596wr.md) — A custom string your app uses to identify the app intent.

### UISceneAppIntent Implementations

- [`contentIdentifier`](../uisceneappintent/contentidentifier.md) — A custom string your app uses to identify the app intent.
