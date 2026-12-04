---
title: "value(for:)"
path: /documentation/coremedia/cmtypedtag/category-swift.struct/value(for:)
url: https://developer.apple.com/documentation/coremedia/cmtypedtag/category-swift.struct/value(for:)
kind: method
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# value(for:)

*Instance Method*

Convert a tag value into a typed value valid for this category, if possible.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func value(for tagValue: CMTag.Value) -> TypedValue?
```

## Parameters

- `tagValue`: The tag value to convert to a typed value.

## Return Value

A value of type `TypedValue` containing the tag value, or `nil` if the tag value couldn’t be converted to a `TypedValue`.

## See Also

### Transforming Tag Values

- [`tagValue(for:)`](tagvalue(for_)~e4d739.md) — Convert a typed value to a raw tag value for this category.
