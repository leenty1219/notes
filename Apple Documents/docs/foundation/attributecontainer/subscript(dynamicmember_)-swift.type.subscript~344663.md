---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributecontainer/subscript(dynamicmember:)-swift.type.subscript
url: https://developer.apple.com/documentation/foundation/attributecontainer/subscript(dynamicmember:)-swift.type.subscript
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(dynamicMember:)

*Type Subscript*

Returns a modified attribute container as part of building a chain of attributes, for use as a static method.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static subscript<K>(dynamicMember keyPath: KeyPath<AttributeDynamicLookup, K>) -> AttributeContainer.Builder<K> where K : AttributedStringKey { get }
```

## Discussion

This method returns an [`AttributeContainer.Builder`](builder.md), which allows you to chain multiple attributes in a single call, like this:

```swift
// An attribute container with the link and backgroundColor attributes.
let myContainer = AttributeContainer.link(myURL).backgroundColor(.yellow)
```

## See Also

### Accessing Attributes

- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the attribute that corresponds to a specified key.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-657oj~9fb488.md) — Returns the attribute that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3jcvx~0664b8.md) — Returns the attribute container that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-60ps5~4f5a4a.md) — Returns a modified attribute container as part of building a chain of attributes.
- [`AttributedStringKey`](../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`AttributeContainer.Builder`](builder.md) — A type that iteratively builds attribute containers by setting attribute values.
