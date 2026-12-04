---
title: "likelyLanguageKey"
path: /documentation/foundation/stringencodingdetectionoptionskey/likelylanguagekey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey/likelylanguagekey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# likelyLanguageKey

*Type Property*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let likelyLanguageKey: StringEncodingDetectionOptionsKey
```

## Discussion

Option specifying the likely two-letter ISO 639-1 language code for the converted string. Use this when you have prior knowledge about the expected language of the converted string. The corresponding value for this key is an `NSString` object. If no value is specified, the language of the converted string is not considered.

## See Also

### Type Properties

- [`allowLossyKey`](allowlossykey.md)
- [`disallowedEncodingsKey`](disallowedencodingskey.md)
- [`fromWindowsKey`](fromwindowskey.md)
- [`lossySubstitutionKey`](lossysubstitutionkey.md)
- [`suggestedEncodingsKey`](suggestedencodingskey.md)
- [`useOnlySuggestedEncodingsKey`](useonlysuggestedencodingskey.md)
