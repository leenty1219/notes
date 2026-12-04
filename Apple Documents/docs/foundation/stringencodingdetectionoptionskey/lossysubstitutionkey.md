---
title: "lossySubstitutionKey"
path: /documentation/foundation/stringencodingdetectionoptionskey/lossysubstitutionkey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey/lossysubstitutionkey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lossySubstitutionKey

*Type Property*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let lossySubstitutionKey: StringEncodingDetectionOptionsKey
```

## Discussion

Option specifying the string used to substitute for any unsupported characters when converting to a lossy string encoding. If a `@(NO)` value is specified for `NSStringEncodingDetectionAllowLossyKey`, this option has no effect. The corresponding value for this key is an `NSString` object. By default, this value is `U+FFFD`.

## See Also

### Type Properties

- [`allowLossyKey`](allowlossykey.md)
- [`disallowedEncodingsKey`](disallowedencodingskey.md)
- [`fromWindowsKey`](fromwindowskey.md)
- [`likelyLanguageKey`](likelylanguagekey.md)
- [`suggestedEncodingsKey`](suggestedencodingskey.md)
- [`useOnlySuggestedEncodingsKey`](useonlysuggestedencodingskey.md)
