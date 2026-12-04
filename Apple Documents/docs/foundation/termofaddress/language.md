---
title: "language"
path: /documentation/foundation/termofaddress/language
url: https://developer.apple.com/documentation/foundation/termofaddress/language
kind: property
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# language

*Instance Property*

The specific language associated with a term of address.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var language: Locale.Language? { get }
```

## Discussion

This property is only set for terms of address created through the [`localized(language:pronouns:)`](localized(language_pronouns_)~a0511f.md) function. This property is `nil` otherwise.

## See Also

### Defining your own terms of address

- [`localized(language:pronouns:)`](localized(language_pronouns_)~a0511f.md) — Returns a term of address restricted to a specific language for a group of pronouns.
- [`pronouns`](pronouns.md) — The pronouns associated with a term of address.
