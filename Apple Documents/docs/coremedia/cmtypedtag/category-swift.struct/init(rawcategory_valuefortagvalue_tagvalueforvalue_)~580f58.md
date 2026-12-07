---
title: "init(rawCategory:valueForTagValue:tagValueForValue:)"
path: /documentation/coremedia/cmtypedtag/category-swift.struct/init(rawcategory:valuefortagvalue:tagvalueforvalue:)
url: https://developer.apple.com/documentation/coremedia/cmtypedtag/category-swift.struct/init(rawcategory:valuefortagvalue:tagvalueforvalue:)
kind: init
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(rawCategory:valueForTagValue:tagValueForValue:)

*Initializer*

Creates a new tag category instance with defined mappings between a raw and typed tag value.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(rawCategory: CMTypedTag<TypedValue>.RawCategory, valueForTagValue: @escaping @Sendable (CMTag.Value) -> TypedValue?, tagValueForValue: @escaping @Sendable (TypedValue) -> CMTag.Value)
```

## Parameters

- `rawCategory`: A raw 64-bit identifier for the category.
- `valueForTagValue`: A mapping from an internal tag value to a typed value.
- `tagValueForValue`: A mapping from a typed value to an internal value stored in the tag.

## Discussion

> **Important**
>
>  To ensure that your category is valid, use an existing static category listed in [Creating Typed Categories](../category-swift.struct.md#Creating-Typed-Categories) rather than creating an instance yourself.
