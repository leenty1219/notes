---
title: "hasCommonParent(with:)"
path: /documentation/foundation/locale/language-swift.struct/hascommonparent(with:)
url: https://developer.apple.com/documentation/foundation/locale/language-swift.struct/hascommonparent(with:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# hasCommonParent(with:)

*Instance Method*

Returns a Boolean value that indicates if the given language shares a common parent with this language.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func hasCommonParent(with language: Locale.Language) -> Bool
```

## Parameters

- `language`: A language to compare parentage with.

## Return Value

`true` if this language and language share a common parent; `false` otherwise.

## See Also

### Examining language relationships

- [`parent`](parent.md) — The parent language of this language, if available.
- [`isEquivalent(to:)`](isequivalent(to_)~f4c254.md) — Returns a Boolean value that indicates whether this language and another language are equivalent after expanding missing components.
