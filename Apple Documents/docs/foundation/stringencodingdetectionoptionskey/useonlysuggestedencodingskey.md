---
title: "useOnlySuggestedEncodingsKey"
path: /documentation/foundation/stringencodingdetectionoptionskey/useonlysuggestedencodingskey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey/useonlysuggestedencodingskey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# useOnlySuggestedEncodingsKey

*Type Property*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let useOnlySuggestedEncodingsKey: StringEncodingDetectionOptionsKey
```

## Discussion

Option specifying whether to only consider suggested string encodings. Use this only if you specify a value for `NSStringEncodingDetectionSuggestedEncodingsKey`. The corresponding value for this key is an `NSNumber` object containing a Boolean value. By default, this value is `@(NO)`.

## See Also

### Type Properties

- [`allowLossyKey`](allowlossykey.md)
- [`disallowedEncodingsKey`](disallowedencodingskey.md)
- [`fromWindowsKey`](fromwindowskey.md)
- [`likelyLanguageKey`](likelylanguagekey.md)
- [`lossySubstitutionKey`](lossysubstitutionkey.md)
- [`suggestedEncodingsKey`](suggestedencodingskey.md)
