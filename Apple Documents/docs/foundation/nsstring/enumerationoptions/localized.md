---
title: "localized"
path: /documentation/foundation/nsstring/enumerationoptions/localized
url: https://developer.apple.com/documentation/foundation/nsstring/enumerationoptions/localized
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localized

*Type Property*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var localized: NSString.EnumerationOptions { get }
```

## Discussion

Causes the enumeration to occur using the current locale. This does not make a difference in line, paragraph, or composed character sequence enumeration, but it may for words or sentences.

## See Also

### Constants

- [`byLines`](bylines.md)
- [`byParagraphs`](byparagraphs.md)
- [`byComposedCharacterSequences`](bycomposedcharactersequences.md)
- [`byWords`](bywords.md)
- [`bySentences`](bysentences.md)
- [`reverse`](reverse.md)
- [`substringNotRequired`](substringnotrequired.md)
