---
title: "extendedLanguageTag"
path: /documentation/avfoundation/avcompositiontrack/extendedlanguagetag
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/extendedlanguagetag
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# extendedLanguageTag

*Instance Property*

The language tag of the track.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var extendedLanguageTag: String? { get }
```

## Discussion

The value is a [BCP-47](https://tools.ietf.org/html/bcp47) language tag, or `nil` if the track doesn’t specify a language tag.

## See Also

### Accessing language support

- [`languageCode`](languagecode.md) — The language code of the track.
