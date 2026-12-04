---
title: "languageCode"
path: /documentation/avfoundation/avcompositiontrack/languagecode
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/languagecode
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# languageCode

*Instance Property*

The language code of the track.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var languageCode: String? { get }
```

## Discussion

The value is an ISO 639-2/T language code, or `nil` if the track doesn’t specify a language code.

## See Also

### Accessing language support

- [`extendedLanguageTag`](extendedlanguagetag.md) — The language tag of the track.
