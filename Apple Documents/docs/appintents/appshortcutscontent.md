---
title: "AppShortcutsContent"
path: /documentation/appintents/appshortcutscontent
url: https://developer.apple.com/documentation/appintents/appshortcutscontent
kind: protocol
module: App Intents
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# AppShortcutsContent

*Protocol*

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```swift
protocol AppShortcutsContent
```

## Topics

### Instance Properties

- [`appShortcuts`](appshortcutscontent/appshortcuts.md)

## See Also

### App Shortcut definition

- [`AppShortcut`](appshortcut.md) — A type that defines a preconfigured shortcut for a specific app intent.
- [`AppShortcutPhrase`](appshortcutphrase.md) — A spoken phrase that causes the system to run the corresponding App Shortcut.
- [`AppShortcutPhraseToken`](appshortcutphrasetoken.md) — Dynamic values you can include in the spoken phrases that run your shortcut.
- [`NegativeAppShortcutPhrase`](negativeappshortcutphrase.md) — An object that represents a negative phrase.
- [`NegativeAppShortcutPhrases`](negativeappshortcutphrases.md) — This is a set of negative phrases, which will all be added to the app-level negative training set. All the training data specified here, will be used to completely bypass your app
- [`NSAppIconActionTintColorName`](../bundleresources/information-property-list/cfbundleicons/cfbundleprimaryicon/nsappiconactiontintcolorname.md) — The tint color to apply to text and symbols in the App Shortcuts platter.
- [`NSAppIconComplementingColorNames`](../bundleresources/information-property-list/cfbundleicons/cfbundleprimaryicon/nsappiconcomplementingcolornames.md) — The names of the colors to use for the background of the App Shortcuts platter.
- [`AppShortcutsBuilder`](appshortcutsbuilder.md) — A result builder that allows you to declaratively describe the App Shortcuts that your app provides.
- [`ShortcutTileColor`](shortcuttilecolor.md) — Describes the colors a shortcut tile in the Shortcuts app.
