---
title: "allowLossyKey"
path: /documentation/foundation/stringencodingdetectionoptionskey/allowlossykey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey/allowlossykey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowLossyKey

*Type Property*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let allowLossyKey: StringEncodingDetectionOptionsKey
```

## Discussion

Option specifying whether to allow lossy string conversion. The corresponding value for this key is an `NSNumber` object containing a Boolean value. If `@(NO)`, the a lossy string encoding may not be chosen. By default, this value is `@(YES)`.

## See Also

### Type Properties

- [`disallowedEncodingsKey`](disallowedencodingskey.md)
- [`fromWindowsKey`](fromwindowskey.md)
- [`likelyLanguageKey`](likelylanguagekey.md)
- [`lossySubstitutionKey`](lossysubstitutionkey.md)
- [`suggestedEncodingsKey`](suggestedencodingskey.md)
- [`useOnlySuggestedEncodingsKey`](useonlysuggestedencodingskey.md)
