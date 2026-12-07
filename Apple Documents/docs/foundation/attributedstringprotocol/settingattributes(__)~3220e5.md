---
title: "settingAttributes(_:)"
path: /documentation/foundation/attributedstringprotocol/settingattributes(_:)
url: https://developer.apple.com/documentation/foundation/attributedstringprotocol/settingattributes(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# settingAttributes(_:)

*Instance Method*

Returns an attributed string by setting the attributed string’s attributes to those in a specified attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func settingAttributes(_ attributes: AttributeContainer) -> AttributedString
```

## Parameters

- `attributes`: The attribute container with the attributes to apply.

## Return Value

An attributed string from setting the attributed string’s attributes to those in a specified attribute container.

## See Also

### Applying Attributes

- [`mergingAttributes(_:mergePolicy:)`](mergingattributes(__mergepolicy_)~c0c64c.md) — Returns an attributed string by merging the attributed string’s attributes with those in a specified attribute container.
- [`AttributedString.AttributeMergePolicy`](../attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
- [`replacingAttributes(_:with:)`](replacingattributes(__with_)~1f5247.md) — Returns an attributed string by replacing occurrences of attributes in one attribute container with those in another attribute container.
