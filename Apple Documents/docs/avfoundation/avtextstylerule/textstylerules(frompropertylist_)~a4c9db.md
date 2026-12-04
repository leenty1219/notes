---
title: "textStyleRules(fromPropertyList:)"
path: /documentation/avfoundation/avtextstylerule/textstylerules(frompropertylist:)
url: https://developer.apple.com/documentation/avfoundation/avtextstylerule/textstylerules(frompropertylist:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# textStyleRules(fromPropertyList:)

*Type Method*

Creates an array of text style rule objects from the specified property-list object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class func textStyleRules(fromPropertyList plist: Any) -> [AVTextStyleRule]?
```

## Parameters

- `plist`: A property-list object containing the text style data.

## Return Value

An array of `AVTextStyleRule` objects corresponding to the style information in the property-list object.

## Discussion

Use this method to create new text style rule objects based on data you previously converted to a property-list format using the [`propertyList(for:)`](propertylist(for_)~d584d9.md) class method.

## See Also

### Creating and initializing style rules

- [`init(textMarkupAttributes:)`](init(textmarkupattributes_)~8e1aca.md) — Creates a text style rule object with the specified style attributes.
- [`init(textMarkupAttributes:textSelector:)`](init(textmarkupattributes_textselector_)~0b9a1b.md) — Creates a text style rule object with the specified style attributes and text range information.
