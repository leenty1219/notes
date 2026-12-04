---
title: "kCTFontFeatureSelectorSettingKey"
path: /documentation/coretext/kctfontfeatureselectorsettingkey
url: https://developer.apple.com/documentation/coretext/kctfontfeatureselectorsettingkey
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontFeatureSelectorSettingKey

*Global Variable*

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontFeatureSelectorSettingKey: CFString
```

## Discussion

Key to be used with a selector dictionary to get or specify the current setting for the selector. This value is a `CFBooleanRef` object to indicate whether this selector is on or off. If this key is not present, the default setting is used.

## See Also

### Constants

- [`kCTFontFeatureTypeIdentifierKey`](kctfontfeaturetypeidentifierkey.md)
- [`kCTFontFeatureTypeNameKey`](kctfontfeaturetypenamekey.md)
- [`kCTFontFeatureTypeExclusiveKey`](kctfontfeaturetypeexclusivekey.md)
- [`kCTFontFeatureTypeSelectorsKey`](kctfontfeaturetypeselectorskey.md)
- [`kCTFontFeatureSelectorIdentifierKey`](kctfontfeatureselectoridentifierkey.md)
- [`kCTFontFeatureSelectorNameKey`](kctfontfeatureselectornamekey.md)
- [`kCTFontFeatureSelectorDefaultKey`](kctfontfeatureselectordefaultkey.md)
- [`kCTFontFeatureSampleTextKey`](kctfontfeaturesampletextkey.md)
- [`kCTFontFeatureTooltipTextKey`](kctfontfeaturetooltiptextkey.md)
