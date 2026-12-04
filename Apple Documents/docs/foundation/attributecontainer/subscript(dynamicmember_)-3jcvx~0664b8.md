---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/attributecontainer/subscript(dynamicmember:)-3jcvx
url: https://developer.apple.com/documentation/foundation/attributecontainer/subscript(dynamicmember:)-3jcvx
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Returns the attribute container that corresponds to a specified key path.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript<S>(dynamicMember keyPath: KeyPath<AttributeScopes, S.Type>) -> ScopedAttributeContainer<S> where S : AttributeScope { get set }
```

## Discussion

Use this subscript when you need to work with an explicit attribute scope. For example, the SwiftUI [`foregroundColor`](../attributescopes/swiftuiattributes/foregroundcolor.md) attribute overrides the attribute in the AppKit and UIKit scopes with the same name. If you work with both the SwiftUI and UIKit scopes, you can use the syntax `myAttributeContainer.uiKit.foregroundColor` to disambiguate and explicitly use the UIKit attribute.

## See Also

### Accessing Attributes

- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the attribute that corresponds to a specified key.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-657oj~9fb488.md) — Returns the attribute that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-60ps5~4f5a4a.md) — Returns a modified attribute container as part of building a chain of attributes.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-swift.type.subscript~344663.md) — Returns a modified attribute container as part of building a chain of attributes, for use as a static method.
- [`AttributedStringKey`](../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`AttributeContainer.Builder`](builder.md) — A type that iteratively builds attribute containers by setting attribute values.
