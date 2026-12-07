---
title: "mergeAttributes(_:mergePolicy:)"
path: /documentation/foundation/attributedstringattributemutation/mergeattributes(_:mergepolicy:)
url: https://developer.apple.com/documentation/foundation/attributedstringattributemutation/mergeattributes(_:mergepolicy:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# mergeAttributes(_:mergePolicy:)

*Instance Method*

Merges the attributed string’s attributes with those in a specified attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func mergeAttributes(_ attributes: AttributeContainer, mergePolicy: AttributedString.AttributeMergePolicy)
```

## Parameters

- `attributes`: The attribute container with the attributes to merge.
- `mergePolicy`: A policy to use when resolving conflicts between this string’s attributes and those in `attributes`.

## See Also

### Mutating the String’s Attributes

- [`setAttributes(_:)`](setattributes(__)~2b83be.md) — Sets the attributed string’s attributes to those in a specified attribute container.
- [`replaceAttributes(_:with:)`](replaceattributes(__with_)~e2bf46.md) — Replaces the attributed string’s attributes with those in a specified attribute container.
