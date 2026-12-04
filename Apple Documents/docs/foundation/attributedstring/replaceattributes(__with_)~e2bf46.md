---
title: "replaceAttributes(_:with:)"
path: /documentation/foundation/attributedstring/replaceattributes(_:with:)
url: https://developer.apple.com/documentation/foundation/attributedstring/replaceattributes(_:with:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# replaceAttributes(_:with:)

*Instance Method*

Replaces occurrences of attributes in one attribute container with those in another attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func replaceAttributes(_ attributes: AttributeContainer, with others: AttributeContainer)
```

## Parameters

- `attributes`: The existing attributes to replace.
- `others`: The new attributes to apply.

## See Also

### Applying and Modifying Attributes

- [`setAttributes(_:)`](setattributes(__)~2b83be.md) — Sets the attributed string’s attributes to those in a specified attribute container.
- [`mergeAttributes(_:mergePolicy:)`](mergeattributes(__mergepolicy_)~ef3d4d.md) — Merges the attributed string’s attributes with those in a specified attribute container.
- [`AttributedString.AttributeMergePolicy`](attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
- [`AttributedStringAttributeMutation`](../attributedstringattributemutation.md) — A protocol that defines in-place mutations for attributes in an attributed string.
