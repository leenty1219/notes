---
title: "extendedLanguageTag"
path: /documentation/avfoundation/avmutablemetadataitem/extendedlanguagetag
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem/extendedlanguagetag
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# extendedLanguageTag

*Instance Property*

The IETF BCP 47 (RFC 4646) language identifier of the metadata item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var extendedLanguageTag: String? { get set }
```

## Discussion

The value may be `nil` if no language tag information is available.

## See Also

### Accessing language support

- [`locale`](locale.md) — The locale for a mutable metadata item.
