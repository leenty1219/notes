---
title: "AssistantSchemas.BooksIntent"
path: /documentation/appintents/assistantschemas/booksintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/booksintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.BooksIntent

*Protocol*

Assistant schema conformance for app intents that offer ebook and audiobook functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol BooksIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`navigatePage`](booksintent/navigatepage.md) — The app intent conforms to the schema for navigating to a specific page of an ebook. *(deprecated)*
- [`openBook`](booksintent/openbook.md) — The app intent conforms to the schema for opening an ebook. *(deprecated)*
- [`playAudiobook`](booksintent/playaudiobook.md) — The app intent conforms to the schema for playing an audiobook. *(deprecated)*
- [`search`](booksintent/search.md) — The app intent conforms to the schema for searching an ebook or audiobook library. *(deprecated)*
- [`updateCharacterSpacing`](booksintent/updatecharacterspacing.md) — The app intent conforms to the schema for updating the character spacing. *(deprecated)*
- [`updateFontSize`](booksintent/updatefontsize.md) — The app intent conforms to the schema for updating the font size. *(deprecated)*
- [`updateLineSpacing`](booksintent/updatelinespacing.md) — The app intent conforms to the schema for updating the line spacing. *(deprecated)*
- [`updateSettings`](booksintent/updatesettings.md) — The app intent conforms to the schema for updating settings for an ebook. *(deprecated)*
- [`updateWordSpacing`](booksintent/updatewordspacing.md) — The app intent conforms to the schema for updating the spacing between words. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
