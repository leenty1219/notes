---
title: "replacingAttributes(_:with:)"
path: /documentation/foundation/attributedstringprotocol/replacingattributes(_:with:)
url: https://developer.apple.com/documentation/foundation/attributedstringprotocol/replacingattributes(_:with:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# replacingAttributes(_:with:)

*Instance Method*

Returns an attributed string by replacing occurrences of attributes in one attribute container with those in another attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func replacingAttributes(_ attributes: AttributeContainer, with others: AttributeContainer) -> AttributedString
```

## Parameters

- `attributes`: The existing attributes to replace.
- `others`: The new attributes to apply.

## Return Value

An attributed string created by replacing occurrences of attributes in one attribute container with those in another attribute container.

## See Also

### Applying Attributes

- [`settingAttributes(_:)`](settingattributes(__)~3220e5.md) — Returns an attributed string by setting the attributed string’s attributes to those in a specified attribute container.
- [`mergingAttributes(_:mergePolicy:)`](mergingattributes(__mergepolicy_)~c0c64c.md) — Returns an attributed string by merging the attributed string’s attributes with those in a specified attribute container.
- [`AttributedString.AttributeMergePolicy`](../attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
