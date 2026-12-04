---
title: "lineDirection(forLanguage:)"
path: /documentation/foundation/nslocale/linedirection(forlanguage:)
url: https://developer.apple.com/documentation/foundation/nslocale/linedirection(forlanguage:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lineDirection(forLanguage:)

*Type Method*

Returns the direction of the sequence of lines for the specified ISO language code.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func lineDirection(forLanguage isoLangCode: String) -> NSLocale.LanguageDirection
```

## Parameters

- `isoLangCode`: The ISO language code.

## Return Value

Returns the direction in which lines appear in the specified language. See [`NSLocale.LanguageDirection`](languagedirection.md) for possible values. If the appropriate direction can’t be determined [`NSLocale.LanguageDirection.unknown`](languagedirection/unknown.md) is returned.

## See Also

### Getting Line and Character Direction for a Language

- [`characterDirection(forLanguage:)`](characterdirection(forlanguage_)~25cc02.md) — Returns the direction of the sequence of characters in a line for the specified ISO language code.
- [`NSLocale.LanguageDirection`](languagedirection.md) — The directions that a language may take across a page of text.
