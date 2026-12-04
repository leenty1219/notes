---
title: "init(intent:phrases:shortTitle:systemImageName:parameterPresentation:)"
path: /documentation/appintents/appshortcut/init(intent:phrases:shorttitle:systemimagename:parameterpresentation:)
url: https://developer.apple.com/documentation/appintents/appshortcut/init(intent:phrases:shorttitle:systemimagename:parameterpresentation:)
kind: init
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(intent:phrases:shortTitle:systemImageName:parameterPresentation:)

*Initializer*

Initializes an App Shortcut with phrases that run the app intent, a title, an image, and specified parameters.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init<Intent, Value, Parameter, ParameterKeyPath>(intent: Intent, phrases: [AppShortcutPhrase<Intent>], shortTitle: LocalizedStringResource, systemImageName: String, parameterPresentation: AppShortcutParameterPresentation<Intent, Value, Parameter, ParameterKeyPath>) where Intent : AppIntent, Value : _IntentValue, Value : Sendable, Parameter : IntentParameter<Value>, ParameterKeyPath : KeyPath<Intent, Parameter>
```

## Parameters

- `intent`: The `AppIntent` associated with the `AppShortcut`.
- `phrases`: An array of `AppShortcutPhrases` associated with the `AppShortcut`.
- `shortTitle`: A `LocalizedStringResource` representing the short title of the `AppShortcut`.
- `systemImageName`: A `String` representing the system image name for the `AppShortcut`.
- `parameterPresentation`: An `AppShortcutParameterPresentation` object associated with the `AppShortcut`.

## Discussion

Use this initializer to create an App Shortcut for your app intent that people discover in the Shortcuts app and that they can run using the Action button on supported iPhone models.

## See Also

### Creating an app shortcut

- [`init(intent:phrases:shortTitle:systemImageName:)`](init(intent_phrases_shorttitle_systemimagename_)-8yntq~c275a7.md) — Initializes an App Shortcut with phrases that run the app intent, a title, and an image.
- [`init(intent:phrases:shortTitle:systemImageName:)`](init(intent_phrases_shorttitle_systemimagename_)-2hk1x~9921e2.md) — Initializes an App Shortcut with phrases that run the app intent, a title, and an image. *(deprecated)*
