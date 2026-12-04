---
title: "locale"
path: /documentation/avfoundation/avmutablemetadataitem/locale
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem/locale
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# locale

*Instance Property*

The locale for a mutable metadata item.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var locale: Locale? { get set }
```

## Discussion

The locale may be `nil` if no locale information is available for the item.

## See Also

### Accessing language support

- [`extendedLanguageTag`](extendedlanguagetag.md) — The IETF BCP 47 (RFC 4646) language identifier of the metadata item.
