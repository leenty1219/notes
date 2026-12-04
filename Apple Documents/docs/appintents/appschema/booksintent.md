---
title: "AppSchema.BooksIntent"
path: /documentation/appintents/appschema/booksintent
url: https://developer.apple.com/documentation/appintents/appschema/booksintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.BooksIntent

*Protocol*

Identifies intent schemas in the books domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol BooksIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`navigatePage`](booksintent/navigatepage.md) — An intent schema that navigates to the next or previous page.
- [`openBook`](booksintent/openbook.md) — An intent schema that opens the specified book.
- [`playAudiobook`](booksintent/playaudiobook.md) — An intent schema that plays an audiobook. *(deprecated)*
- [`search`](booksintent/search.md) — An intent schema that opens the app and searches for the given term. *(deprecated)*
- [`updateCharacterSpacing`](booksintent/updatecharacterspacing.md) — An intent schema that updates the character spacing for a book.
- [`updateFontSize`](booksintent/updatefontsize.md) — An intent schema that updates the font size for a book.
- [`updateLineSpacing`](booksintent/updatelinespacing.md) — An intent schema that updates the line spacing for a book.
- [`updateSettings`](booksintent/updatesettings.md) — An intent schema that updates the settings for a book.
- [`updateWordSpacing`](booksintent/updatewordspacing.md) — An intent schema that updates the word spacing for a book.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`navigatePage`](booksintent/navigatepage.md) — An intent schema that navigates to the next or previous page.
- [`openBook`](booksintent/openbook.md) — An intent schema that opens the specified book.
- [`updateCharacterSpacing`](booksintent/updatecharacterspacing.md) — An intent schema that updates the character spacing for a book.
- [`updateFontSize`](booksintent/updatefontsize.md) — An intent schema that updates the font size for a book.
- [`updateLineSpacing`](booksintent/updatelinespacing.md) — An intent schema that updates the line spacing for a book.
- [`updateSettings`](booksintent/updatesettings.md) — An intent schema that updates the settings for a book.
- [`updateWordSpacing`](booksintent/updatewordspacing.md) — An intent schema that updates the word spacing for a book.
