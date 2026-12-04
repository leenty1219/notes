---
title: "merging(_:mergePolicy:)"
path: /documentation/foundation/attributecontainer/merging(_:mergepolicy:)
url: https://developer.apple.com/documentation/foundation/attributecontainer/merging(_:mergepolicy:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# merging(_:mergePolicy:)

*Instance Method*

Returns an attribute container by merging the container’s attributes with those in another attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func merging(_ other: AttributeContainer, mergePolicy: AttributedString.AttributeMergePolicy = .keepNew) -> AttributeContainer
```

## Parameters

- `other`: The attribute container with the attributes to merge.
- `mergePolicy`: A policy to use when resolving conflicts between this string’s attributes and those in `other`.

## Return Value

An attribute container created by merging the source container’s attributes with those in another attribute container.

## See Also

### Modifying Attributes

- [`merge(_:mergePolicy:)`](merge(__mergepolicy_)~b81cc6.md) — Merges the container’s attributes with those in another attribute container.
- [`AttributedString.AttributeMergePolicy`](../attributedstring/attributemergepolicy.md) — An enumeration of behaviors to apply when merging attributes.
