---
title: "CTFontDescriptorProgressHandler"
path: /documentation/coretext/ctfontdescriptorprogresshandler
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorprogresshandler
kind: typealias
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontDescriptorProgressHandler

*Type Alias*

The progress callback type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CTFontDescriptorProgressHandler = (CTFontDescriptorMatchingState, CFDictionary) -> Bool
```

## Discussion

Use this callback type with [`CTFontDescriptorMatchFontDescriptorsWithProgressHandler(_:_:_:)`](ctfontdescriptormatchfontdescriptorswithprogresshandler(______)~b40d19.md).

## See Also

### Data Types

- [`ATSFontRef`](atsfontref.md)
- [`CTFontCollectionSortDescriptorsCallback`](ctfontcollectionsortdescriptorscallback.md) — The collection sorting callback type.
