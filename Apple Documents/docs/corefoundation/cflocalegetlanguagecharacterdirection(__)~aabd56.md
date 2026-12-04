---
title: "CFLocaleGetLanguageCharacterDirection(_:)"
path: /documentation/corefoundation/cflocalegetlanguagecharacterdirection(_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalegetlanguagecharacterdirection(_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFLocaleGetLanguageCharacterDirection(_:)

*Function*

Returns the character direction for the specified ISO language code.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFLocaleGetLanguageCharacterDirection(_ isoLangCode: CFString!) -> CFLocaleLanguageDirection
```

## Parameters

- `isoLangCode`: The ISO language code.

## Return Value

The character direction for the language. See [`CFLocaleLanguageDirection`](cflocalelanguagedirection.md) for possible values. If the appropriate direction can’t be determined, [`CFLocaleLanguageDirection.unknown`](cflocalelanguagedirection/unknown.md) is returned.

## See Also

### Getting Line and Character Direction for a Language

- [`CFLocaleGetLanguageLineDirection(_:)`](cflocalegetlanguagelinedirection(__)~b1211c.md) — Returns the line direction for the specified ISO language code.
