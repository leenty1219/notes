---
title: "languageCode"
path: /documentation/avfoundation/avassetwriterinput/languagecode
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/languagecode
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# languageCode

*Instance Property*

The language code of the input’s track.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var languageCode: String? { get set }
```

## Discussion

Specify an ISO 639-2/T language code value, or `nil` to prevent the writer from writing a language code.

## See Also

### Configuring language support

- [`extendedLanguageTag`](extendedlanguagetag.md) — The extended language for the input’s track.
