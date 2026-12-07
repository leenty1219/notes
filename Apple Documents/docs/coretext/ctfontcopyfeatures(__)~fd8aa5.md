---
title: "CTFontCopyFeatures(_:)"
path: /documentation/coretext/ctfontcopyfeatures(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopyfeatures(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyFeatures(_:)

*Function*

Returns an array of font features.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyFeatures(_ font: CTFont) -> CFArray?
```

## Parameters

- `font`: The font reference.

## Return Value

An array of font feature dictionaries for the font reference.

## See Also

### Getting Font Features

- [`CTFontCopyFeatureSettings(_:)`](ctfontcopyfeaturesettings(__)~6c30ed.md) — Returns an array of font feature-setting tuples.
