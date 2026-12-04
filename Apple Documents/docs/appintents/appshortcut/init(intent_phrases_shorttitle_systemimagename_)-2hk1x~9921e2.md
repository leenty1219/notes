---
title: "init(intent:phrases:shortTitle:systemImageName:)"
path: /documentation/appintents/appshortcut/init(intent:phrases:shorttitle:systemimagename:)-2hk1x
url: https://developer.apple.com/documentation/appintents/appshortcut/init(intent:phrases:shorttitle:systemimagename:)-2hk1x
kind: init
module: App Intents
platforms: "iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS, watchOS 9.0+ (deprecated 10.0)"
---

# init(intent:phrases:shortTitle:systemImageName:)

*Initializer*

Initializes an App Shortcut with phrases that run the app intent, a title, and an image.

**Availability:** iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS, watchOS 9.0+ (deprecated 10.0)

```swift
init<Intent>(intent: Intent, phrases: [AppShortcutPhrase<Intent>], shortTitle: LocalizedStringResource? = nil, systemImageName: String? = nil) where Intent : AppIntent
```

## Discussion

Use this initializer to create an App Shortcut for your app intent that people discover in the Shortcuts app and that they can run using the Action button on supported iPhone models.

## See Also

### Creating an app shortcut

- [`init(intent:phrases:shortTitle:systemImageName:)`](init(intent_phrases_shorttitle_systemimagename_)-8yntq~c275a7.md) — Initializes an App Shortcut with phrases that run the app intent, a title, and an image.
- [`init(intent:phrases:shortTitle:systemImageName:parameterPresentation:)`](init(intent_phrases_shorttitle_systemimagename_parameterpresentation_)~246dae.md) — Initializes an App Shortcut with phrases that run the app intent, a title, an image, and specified parameters.
