---
title: "init(intent:phrases:shortTitle:systemImageName:)"
path: /documentation/appintents/appshortcut/init(intent:phrases:shorttitle:systemimagename:)-8yntq
url: https://developer.apple.com/documentation/appintents/appshortcut/init(intent:phrases:shorttitle:systemimagename:)-8yntq
kind: init
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(intent:phrases:shortTitle:systemImageName:)

*Initializer*

Initializes an App Shortcut with phrases that run the app intent, a title, and an image.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init<Intent>(intent: Intent, phrases: [AppShortcutPhrase<Intent>], shortTitle: LocalizedStringResource, systemImageName: String) where Intent : AppIntent
```

## Discussion

Use this initializer to create an App Shortcut for your app intent that people discover in the Shortcuts app and that they can run using the Action button on supported iPhone models.

## See Also

### Creating an app shortcut

- [`init(intent:phrases:shortTitle:systemImageName:parameterPresentation:)`](init(intent_phrases_shorttitle_systemimagename_parameterpresentation_)~246dae.md) — Initializes an App Shortcut with phrases that run the app intent, a title, an image, and specified parameters.
- [`init(intent:phrases:shortTitle:systemImageName:)`](init(intent_phrases_shorttitle_systemimagename_)-2hk1x~9921e2.md) — Initializes an App Shortcut with phrases that run the app intent, a title, and an image. *(deprecated)*
