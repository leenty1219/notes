---
title: "textStyleRuleWithTextMarkupAttributes:"
path: /documentation/avfoundation/avtextstylerule/textstylerulewithtextmarkupattributes:
url: https://developer.apple.com/documentation/avfoundation/avtextstylerule/textstylerulewithtextmarkupattributes:
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# textStyleRuleWithTextMarkupAttributes:

*Type Method*

Creates a new text style rule object using the style attributes in the specified dictionary.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```occ
+ (AVTextStyleRule *) textStyleRuleWithTextMarkupAttributes:(NSDictionary<NSString *,id> *) textMarkupAttributes;
```

## Parameters

- `textMarkupAttributes`: A dictionary of style attributes. For a list of supported keys and values that you can include in this dictionary, see `CMTextMarkup.h`.

## Return Value

A new text style rule object with the specified attributes.

## Discussion

This method sets the [`textSelector`](textselector.md) property of the style object to `nil`, which causes the rules to be applied to all of the text in the media item.

## See Also

### Creating and initializing style rules

- [`textStyleRules(fromPropertyList:)`](textstylerules(frompropertylist_)~a4c9db.md) — Creates an array of text style rule objects from the specified property-list object.
- [`textStyleRuleWithTextMarkupAttributes:textSelector:`](textstylerulewithtextmarkupattributes_textselector_~5c017c.md) — Creates a new text style rule object using the specified style attributes and text range information.
- [`init(textMarkupAttributes:)`](init(textmarkupattributes_)~8e1aca.md) — Creates a text style rule object with the specified style attributes.
- [`init(textMarkupAttributes:textSelector:)`](init(textmarkupattributes_textselector_)~0b9a1b.md) — Creates a text style rule object with the specified style attributes and text range information.
