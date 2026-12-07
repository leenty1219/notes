---
title: "mergingAttributes(_:mergePolicy:)"
path: /documentation/foundation/attributedstringprotocol/mergingattributes(_:mergepolicy:)
url: https://developer.apple.com/documentation/foundation/attributedstringprotocol/mergingattributes(_:mergepolicy:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# mergingAttributes(_:mergePolicy:)

*Instance Method*

Returns an attributed string by merging the attributed string’s attributes with those in a specified attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func mergingAttributes(_ attributes: AttributeContainer, mergePolicy: AttributedString.AttributeMergePolicy = .keepNew) -> AttributedString
```

## Parameters

- `attributes`: The attribute container with the attributes to merge.
- `mergePolicy`: A policy to use when resolving conflicts between this string’s attributes and those in `attributes`.

## Return Value

An attributed string from merging the attributed string’s attributes with those in a specified attribute container. In cases where the same attribute exists in both the source string and `attributes`, the `mergePolicy` determines which value the returned string uses.

## See Also

### Applying Attributes

- [`settingAttributes(_:)`](settingattributes(__)~3220e5.md) — Returns an attributed string by setting the attributed string’s attributes to those in a specified attribute container.
- [`AttributedString.AttributeMergePolicy`](../attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
- [`replacingAttributes(_:with:)`](replacingattributes(__with_)~1f5247.md) — Returns an attributed string by replacing occurrences of attributes in one attribute container with those in another attribute container.
