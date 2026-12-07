---
title: "value(onlyIfMatching:)"
path: /documentation/coremedia/cmtag-swift.class/value(onlyifmatching:)
url: https://developer.apple.com/documentation/coremedia/cmtag-swift.class/value(onlyifmatching:)
kind: method
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# value(onlyIfMatching:)

*Instance Method*

Retrieves a tag’s value as a specific type, if and only if it matches a category.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func value<T>(onlyIfMatching category: CMTypedTag<T>.Category) -> T? where T : Sendable
```

## Parameters

- `category`: The category to check if the tag contains.

## Return Value

The value contained in the tag as an instance of type `T` if the category matches. Otherwise, returns `nil`.

## See Also

### Inspecting Tags

- [`rawCategory`](rawcategory-swift.property.md) — The raw 64-bit representation of the tag’s category.
- [`rawTagValue`](rawtagvalue.md) — The tag’s contained value.
