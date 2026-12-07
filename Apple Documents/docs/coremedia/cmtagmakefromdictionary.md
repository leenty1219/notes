---
title: "CMTagMakeFromDictionary"
path: /documentation/coremedia/cmtagmakefromdictionary
url: https://developer.apple.com/documentation/coremedia/cmtagmakefromdictionary
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagMakeFromDictionary

*Function*

Create a new tag from a dictionary object.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CMTag CMTagMakeFromDictionary(CFDictionaryRef dict);
```

## Parameters

- `dict`: The dictionary containing information used to populate the new tag.

## Return Value

A new tag defined by the dictionary values, or [`kCMTagInvalid`](kcmtaginvalid.md) if no tag could be created.

## Discussion

To create a new tag, the dictionary should have values for the [`kCMTagCategoryKey`](kcmtagcategorykey.md), [`kCMTagDataTypeKey`](kcmtagdatatypekey.md), and [`kCMTagValueKey`](kcmtagvaluekey.md) keys.

## See Also

### Creating Tags

- [`CMTagMakeWithFlagsValue`](cmtagmakewithflagsvalue.md) — Creates a new tag with a given category and a value interpreted as a 64-bit flag field.
- [`CMTagMakeWithFloat64Value`](cmtagmakewithfloat64value.md) — Creates a new tag with a given category and a 64-bit floating point value.
- [`CMTagMakeWithOSTypeValue`](cmtagmakewithostypevalue.md) — Creates a new tag with a given category and a 64-bit value for use by the framework.
- [`CMTagMakeWithSInt64Value`](cmtagmakewithsint64value.md) — Creates a new tag with a given category and a 64-bit signed integer.
