---
title: "substringNotRequired"
path: /documentation/foundation/nsstring/enumerationoptions/substringnotrequired
url: https://developer.apple.com/documentation/foundation/nsstring/enumerationoptions/substringnotrequired
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# substringNotRequired

*Type Property*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var substringNotRequired: NSString.EnumerationOptions { get }
```

## Discussion

A way to indicate that the block does not need substring, in which case `nil` will be passed. This is simply a performance shortcut.

## See Also

### Constants

- [`byLines`](bylines.md)
- [`byParagraphs`](byparagraphs.md)
- [`byComposedCharacterSequences`](bycomposedcharactersequences.md)
- [`byWords`](bywords.md)
- [`bySentences`](bysentences.md)
- [`reverse`](reverse.md)
- [`localized`](localized.md)
