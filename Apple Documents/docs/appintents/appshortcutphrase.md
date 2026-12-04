---
title: "AppShortcutPhrase"
path: /documentation/appintents/appshortcutphrase
url: https://developer.apple.com/documentation/appintents/appshortcutphrase
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppShortcutPhrase

*Structure*

A spoken phrase that causes the system to run the corresponding App Shortcut.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct AppShortcutPhrase<Intent> where Intent : AppIntent
```

## Topics

### Creating a shortcut phrase

- [`init(_:)`](appshortcutphrase/init(__)~00a2b9.md)

## Relationships

### Conforms To

- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringInterpolation`](../swift/expressiblebystringinterpolation.md) — A type that can be initialized by string interpolation with a string literal that includes expressions.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.

## See Also

### App Shortcut definition

- [`AppShortcut`](appshortcut.md) — A type that defines a preconfigured shortcut for a specific app intent.
- [`AppShortcutPhraseToken`](appshortcutphrasetoken.md) — Dynamic values you can include in the spoken phrases that run your shortcut.
- [`NegativeAppShortcutPhrase`](negativeappshortcutphrase.md) — An object that represents a negative phrase.
- [`NegativeAppShortcutPhrases`](negativeappshortcutphrases.md) — This is a set of negative phrases, which will all be added to the app-level negative training set. All the training data specified here, will be used to completely bypass your app
- [`NSAppIconActionTintColorName`](../bundleresources/information-property-list/cfbundleicons/cfbundleprimaryicon/nsappiconactiontintcolorname.md) — The tint color to apply to text and symbols in the App Shortcuts platter.
- [`NSAppIconComplementingColorNames`](../bundleresources/information-property-list/cfbundleicons/cfbundleprimaryicon/nsappiconcomplementingcolornames.md) — The names of the colors to use for the background of the App Shortcuts platter.
- [`AppShortcutsBuilder`](appshortcutsbuilder.md) — A result builder that allows you to declaratively describe the App Shortcuts that your app provides.
- [`ShortcutTileColor`](shortcuttilecolor.md) — Describes the colors a shortcut tile in the Shortcuts app.
- [`AppShortcutsContent`](appshortcutscontent.md)
