---
title: "replaceAttributes(_:with:)"
path: /documentation/foundation/attributedsubstring/replaceattributes(_:with:)
url: https://developer.apple.com/documentation/foundation/attributedsubstring/replaceattributes(_:with:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# replaceAttributes(_:with:)

*Instance Method*

Replaces the attributed substring’s attributes with those in a specified attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func replaceAttributes(_ attributes: AttributeContainer, with others: AttributeContainer)
```

## Parameters

- `attributes`: The existing attributes to replace.
- `others`: The new attributes to apply.

## See Also

### Applying and Modifying Attributes

- [`setAttributes(_:)`](setattributes(__)~2b83be.md) — Sets the attributed substring’s attributes to those in a specified attribute container.
- [`mergeAttributes(_:mergePolicy:)`](mergeattributes(__mergepolicy_)~ef3d4d.md) — Merges the attributed string’s attributes with those in a specified attribute container.
- [`AttributedString.AttributeMergePolicy`](../attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
