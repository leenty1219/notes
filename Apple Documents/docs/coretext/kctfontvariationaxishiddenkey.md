---
title: "kCTFontVariationAxisHiddenKey"
path: /documentation/coretext/kctfontvariationaxishiddenkey
url: https://developer.apple.com/documentation/coretext/kctfontvariationaxishiddenkey
kind: var
module: Core Text
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCTFontVariationAxisHiddenKey

*Global Variable*

The key to find out if the axis is hidden.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
let kCTFontVariationAxisHiddenKey: CFString
```

## Discussion

This key contains a [`CFBoolean`](../corefoundation/cfboolean.md) value that is [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) when the font designer recommends the axis not be exposed directly to end users in application interfaces.

Reasons for setting this flag might include that the axis is intended only for programmatic interaction, or is intended for font-internal use by the font developer.

## See Also

### Constants

- [`kCTFontVariationAxisIdentifierKey`](kctfontvariationaxisidentifierkey.md) — Key to get the variation axis identifier.
- [`kCTFontVariationAxisMinimumValueKey`](kctfontvariationaxisminimumvaluekey.md) — Key to get the variation axis minimum value.
- [`kCTFontVariationAxisMaximumValueKey`](kctfontvariationaxismaximumvaluekey.md) — Key to get the variation axis maximum value.
- [`kCTFontVariationAxisDefaultValueKey`](kctfontvariationaxisdefaultvaluekey.md) — Key to get the variation axis default value.
- [`kCTFontVariationAxisNameKey`](kctfontvariationaxisnamekey.md) — Key to get the localized variation axis name string.
