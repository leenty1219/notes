---
title: "AppShortcutsBuilder"
path: /documentation/appintents/appshortcutsbuilder
url: https://developer.apple.com/documentation/appintents/appshortcutsbuilder
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppShortcutsBuilder

*Enumeration*

A result builder that allows you to declaratively describe the App Shortcuts that your app provides.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum AppShortcutsBuilder
```

## Topics

### Building App Shortcuts

- [`buildBlock()`](appshortcutsbuilder/buildblock().md)
- [`buildBlock(_:)`](appshortcutsbuilder/buildblock(__)-110ow~004e33.md)
- [`buildBlock(_:)`](appshortcutsbuilder/buildblock(__)-8xfbe~cba386.md)
- [`buildExpression(_:)`](appshortcutsbuilder/buildexpression(__)-31qci~274c3c.md)
- [`buildExpression(_:)`](appshortcutsbuilder/buildexpression(__)-9u47j~9d0340.md)
- [`buildLimitedAvailability(_:)`](appshortcutsbuilder/buildlimitedavailability(__)~d61a01.md)
- [`buildOptional(_:)`](appshortcutsbuilder/buildoptional(__)-3pbr9~59baca.md)
- [`buildOptional(_:)`](appshortcutsbuilder/buildoptional(__)-4urzx~c532b9.md)

## See Also

### App Shortcut definition

- [`AppShortcut`](appshortcut.md) — A type that defines a preconfigured shortcut for a specific app intent.
- [`AppShortcutPhrase`](appshortcutphrase.md) — A spoken phrase that causes the system to run the corresponding App Shortcut.
- [`AppShortcutPhraseToken`](appshortcutphrasetoken.md) — Dynamic values you can include in the spoken phrases that run your shortcut.
- [`NegativeAppShortcutPhrase`](negativeappshortcutphrase.md) — An object that represents a negative phrase.
- [`NegativeAppShortcutPhrases`](negativeappshortcutphrases.md) — This is a set of negative phrases, which will all be added to the app-level negative training set. All the training data specified here, will be used to completely bypass your app
- [`NSAppIconActionTintColorName`](../bundleresources/information-property-list/cfbundleicons/cfbundleprimaryicon/nsappiconactiontintcolorname.md) — The tint color to apply to text and symbols in the App Shortcuts platter.
- [`NSAppIconComplementingColorNames`](../bundleresources/information-property-list/cfbundleicons/cfbundleprimaryicon/nsappiconcomplementingcolornames.md) — The names of the colors to use for the background of the App Shortcuts platter.
- [`ShortcutTileColor`](shortcuttilecolor.md) — Describes the colors a shortcut tile in the Shortcuts app.
- [`AppShortcutsContent`](appshortcutscontent.md)
