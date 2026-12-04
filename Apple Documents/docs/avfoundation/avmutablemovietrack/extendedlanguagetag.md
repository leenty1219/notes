---
title: "extendedLanguageTag"
path: /documentation/avfoundation/avmutablemovietrack/extendedlanguagetag
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/extendedlanguagetag
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# extendedLanguageTag

*Instance Property*

The language tag of the track.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var extendedLanguageTag: String? { get set }
```

## Discussion

The value is a [BCP-47](https://tools.ietf.org/html/bcp47) language tag, or `nil` if the track doesn’t specify a language tag.

## See Also

### Accessing language support

- [`languageCode`](languagecode.md) — The language code of the track.
