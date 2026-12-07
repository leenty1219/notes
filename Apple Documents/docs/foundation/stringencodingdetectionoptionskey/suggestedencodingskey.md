---
title: "suggestedEncodingsKey"
path: /documentation/foundation/stringencodingdetectionoptionskey/suggestedencodingskey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey/suggestedencodingskey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# suggestedEncodingsKey

*Type Property*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let suggestedEncodingsKey: StringEncodingDetectionOptionsKey
```

## Discussion

Option specifying any suggested string encodings. Use this when you have prior knowledge about the likely or expected encoding. The corresponding value for this key is an `NSArray` of `NSNumber` objects that contain `NSStringEncoding` values. If this option is unspecified, all allowed encodings are evaluated with equal consideration.

## See Also

### Type Properties

- [`allowLossyKey`](allowlossykey.md)
- [`disallowedEncodingsKey`](disallowedencodingskey.md)
- [`fromWindowsKey`](fromwindowskey.md)
- [`likelyLanguageKey`](likelylanguagekey.md)
- [`lossySubstitutionKey`](lossysubstitutionkey.md)
- [`useOnlySuggestedEncodingsKey`](useonlysuggestedencodingskey.md)
