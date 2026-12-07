---
title: "parent"
path: /documentation/foundation/locale/language-swift.struct/parent
url: https://developer.apple.com/documentation/foundation/locale/language-swift.struct/parent
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# parent

*Instance Property*

The parent language of this language, if available.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var parent: Locale.Language? { get }
```

## Discussion

For example, the parent language of `en_US_POSIX` is `en_US`.

If the system can’t determine a parent language, this value is `nil`.

## See Also

### Examining language relationships

- [`hasCommonParent(with:)`](hascommonparent(with_)~8929dc.md) — Returns a Boolean value that indicates if the given language shares a common parent with this language.
- [`isEquivalent(to:)`](isequivalent(to_)~f4c254.md) — Returns a Boolean value that indicates whether this language and another language are equivalent after expanding missing components.
