---
title: "CMTagMakeWithFloat64Value"
path: /documentation/coremedia/cmtagmakewithfloat64value
url: https://developer.apple.com/documentation/coremedia/cmtagmakewithfloat64value
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagMakeWithFloat64Value

*Function*

Creates a new tag with a given category and a 64-bit floating point value.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CMTag CMTagMakeWithFloat64Value(CMTagCategory category, Float64 value);
```

## Parameters

- `category`: The category of the new tag. For available categories, see Tag Category Constants.
- `value`: The value of the new tag.

## Return Value

A new tag with the assigned category containing a 64-bit floating point number, or [`kCMTagInvalid`](kcmtaginvalid.md) if no tag could be created.

## See Also

### Creating Tags

- [`CMTagMakeFromDictionary`](cmtagmakefromdictionary.md) — Create a new tag from a dictionary object.
- [`CMTagMakeWithFlagsValue`](cmtagmakewithflagsvalue.md) — Creates a new tag with a given category and a value interpreted as a 64-bit flag field.
- [`CMTagMakeWithOSTypeValue`](cmtagmakewithostypevalue.md) — Creates a new tag with a given category and a 64-bit value for use by the framework.
- [`CMTagMakeWithSInt64Value`](cmtagmakewithsint64value.md) — Creates a new tag with a given category and a 64-bit signed integer.
