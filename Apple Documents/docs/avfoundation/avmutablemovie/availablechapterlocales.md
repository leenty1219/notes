---
title: "availableChapterLocales"
path: /documentation/avfoundation/avmutablemovie/availablechapterlocales
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/availablechapterlocales
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, visionOS 1.0+, watchOS 1.0+"
---

# availableChapterLocales

*Instance Property*

The locales of the asset’s chapter metadata.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, visionOS 1.0+, watchOS 1.0+

```swift
var availableChapterLocales: [Locale] { get }
```

## See Also

### Accessing chapter metadata

- [`chapterMetadataGroups(bestMatchingPreferredLanguages:)`](chaptermetadatagroups(bestmatchingpreferredlanguages_)~725f81.md) — Returns an array of chapters with a locale that best matches the list of preferred languages.
- [`chapterMetadataGroups(withTitleLocale:containingItemsWithCommonKeys:)`](chaptermetadatagroups(withtitlelocale_containingitemswithcommonkeys_)~46c6f5.md) — Returns an array of chapters that contain the specified title locale and common keys.
