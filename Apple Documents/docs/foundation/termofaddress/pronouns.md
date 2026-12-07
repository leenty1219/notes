---
title: "pronouns"
path: /documentation/foundation/termofaddress/pronouns
url: https://developer.apple.com/documentation/foundation/termofaddress/pronouns
kind: property
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# pronouns

*Instance Property*

The pronouns associated with a term of address.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var pronouns: [Morphology.Pronoun] { get }
```

## Discussion

This property is only set for terms of address created through the [`localized(language:pronouns:)`](localized(language_pronouns_)~a0511f.md) function. Calling this property returns an empty array otherwise.

## See Also

### Defining your own terms of address

- [`localized(language:pronouns:)`](localized(language_pronouns_)~a0511f.md) — Returns a term of address restricted to a specific language for a group of pronouns.
- [`language`](language.md) — The specific language associated with a term of address.
