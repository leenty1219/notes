---
title: "kCTFontFeatureSelectorDefaultKey"
path: /documentation/coretext/kctfontfeatureselectordefaultkey
url: https://developer.apple.com/documentation/coretext/kctfontfeatureselectordefaultkey
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontFeatureSelectorDefaultKey

*Global Variable*

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontFeatureSelectorDefaultKey: CFString
```

## Discussion

Key to be used with a selector dictionary to get the default indicator for the selector. This value is a `CFBooleanRef` object, which if present and true, indicates that this selector is the default setting for the current feature type.

## See Also

### Constants

- [`kCTFontFeatureTypeIdentifierKey`](kctfontfeaturetypeidentifierkey.md)
- [`kCTFontFeatureTypeNameKey`](kctfontfeaturetypenamekey.md)
- [`kCTFontFeatureTypeExclusiveKey`](kctfontfeaturetypeexclusivekey.md)
- [`kCTFontFeatureTypeSelectorsKey`](kctfontfeaturetypeselectorskey.md)
- [`kCTFontFeatureSelectorIdentifierKey`](kctfontfeatureselectoridentifierkey.md)
- [`kCTFontFeatureSelectorNameKey`](kctfontfeatureselectornamekey.md)
- [`kCTFontFeatureSelectorSettingKey`](kctfontfeatureselectorsettingkey.md)
- [`kCTFontFeatureSampleTextKey`](kctfontfeaturesampletextkey.md)
- [`kCTFontFeatureTooltipTextKey`](kctfontfeaturetooltiptextkey.md)
