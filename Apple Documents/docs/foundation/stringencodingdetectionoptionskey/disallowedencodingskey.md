---
title: "disallowedEncodingsKey"
path: /documentation/foundation/stringencodingdetectionoptionskey/disallowedencodingskey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey/disallowedencodingskey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# disallowedEncodingsKey

*Type Property*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let disallowedEncodingsKey: StringEncodingDetectionOptionsKey
```

## Discussion

Option specifying any string encodings not to be considered. The corresponding value for this key is an `NSArray` of `NSNumber` objects that contain `NSStringEncoding` values. If this option is unspecified, no additional string encodings are removed from consideration.

## See Also

### Type Properties

- [`allowLossyKey`](allowlossykey.md)
- [`fromWindowsKey`](fromwindowskey.md)
- [`likelyLanguageKey`](likelylanguagekey.md)
- [`lossySubstitutionKey`](lossysubstitutionkey.md)
- [`suggestedEncodingsKey`](suggestedencodingskey.md)
- [`useOnlySuggestedEncodingsKey`](useonlysuggestedencodingskey.md)
