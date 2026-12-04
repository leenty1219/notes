---
title: "subscript(_:)"
path: /documentation/foundation/attributecontainer/subscript(_:)
url: https://developer.apple.com/documentation/foundation/attributecontainer/subscript(_:)
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(_:)

*Instance Subscript*

Returns the attribute that corresponds to a specified key.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency subscript<T>(_: T.Type) -> T.Value? where T : AttributedStringKey, T.Value : Sendable { get set }
```

## See Also

### Accessing Attributes

- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-657oj~9fb488.md) — Returns the attribute that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3jcvx~0664b8.md) — Returns the attribute container that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-60ps5~4f5a4a.md) — Returns a modified attribute container as part of building a chain of attributes.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-swift.type.subscript~344663.md) — Returns a modified attribute container as part of building a chain of attributes, for use as a static method.
- [`AttributedStringKey`](../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`AttributeContainer.Builder`](builder.md) — A type that iteratively builds attribute containers by setting attribute values.
