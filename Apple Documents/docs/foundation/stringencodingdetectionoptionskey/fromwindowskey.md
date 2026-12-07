---
title: "fromWindowsKey"
path: /documentation/foundation/stringencodingdetectionoptionskey/fromwindowskey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey/fromwindowskey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fromWindowsKey

*Type Property*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let fromWindowsKey: StringEncodingDetectionOptionsKey
```

## Discussion

Option specifying whether to consider string encodings corresponding to Windows codepage numbers. The corresponding value for this key is an `NSNumber` object containing a Boolean value. If `@(YES)`, Windows string encodings are removed from consideration. By default, this value is `@(NO)`.

## See Also

### Type Properties

- [`allowLossyKey`](allowlossykey.md)
- [`disallowedEncodingsKey`](disallowedencodingskey.md)
- [`likelyLanguageKey`](likelylanguagekey.md)
- [`lossySubstitutionKey`](lossysubstitutionkey.md)
- [`suggestedEncodingsKey`](suggestedencodingskey.md)
- [`useOnlySuggestedEncodingsKey`](useonlysuggestedencodingskey.md)
