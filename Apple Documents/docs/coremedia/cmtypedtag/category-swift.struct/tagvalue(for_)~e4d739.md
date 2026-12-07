---
title: "tagValue(for:)"
path: /documentation/coremedia/cmtypedtag/category-swift.struct/tagvalue(for:)
url: https://developer.apple.com/documentation/coremedia/cmtypedtag/category-swift.struct/tagvalue(for:)
kind: method
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# tagValue(for:)

*Instance Method*

Convert a typed value to a raw tag value for this category.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func tagValue(for value: TypedValue) -> CMTag.Value
```

## Parameters

- `value`: The value to convert to a tag value.

## Return Value

The typed value as a wrapped tag value.

## See Also

### Transforming Tag Values

- [`value(for:)`](value(for_)~458305.md) — Convert a tag value into a typed value valid for this category, if possible.
