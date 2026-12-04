---
title: "availableChapterLocales"
path: /documentation/avfoundation/avpartialasyncproperty/availablechapterlocales
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/availablechapterlocales
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# availableChapterLocales

*Type Property*

The locales of an asset’s chapter metadata.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var availableChapterLocales: AVAsyncProperty<Root, [Locale]> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading chapter metadata

- [`loadChapterMetadataGroups(withTitleLocale:containingItemsWithCommonKeys:)`](../avasset/loadchaptermetadatagroups(withtitlelocale_containingitemswithcommonkeys_)~e45cb3.md) — Loads chapter metadata that contains the specified title locale and common keys.
- [`loadChapterMetadataGroups(bestMatchingPreferredLanguages:completionHandler:)`](../avasset/loadchaptermetadatagroups(bestmatchingpreferredlanguages_completionhandler_)~8fc273.md) — Loads chapter metadata with a locale that best matches the list of preferred languages.
