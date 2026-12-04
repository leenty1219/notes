---
title: "generalCategory(_:)"
path: /documentation/regexbuilder/characterclass/generalcategory(_:)
url: https://developer.apple.com/documentation/regexbuilder/characterclass/generalcategory(_:)
kind: method
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# generalCategory(_:)

*Type Method*

Returns a character class that matches any element with the given Unicode general category.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func generalCategory(_ category: Unicode.GeneralCategory) -> CharacterClass
```

## Discussion

For example, when passed `.uppercaseLetter`, this method is equivalent to `/\p{Uppercase_Letter}/` or `/\p{Lu}/`.
