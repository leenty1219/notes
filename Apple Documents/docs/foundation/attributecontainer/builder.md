---
title: "AttributeContainer.Builder"
path: /documentation/foundation/attributecontainer/builder
url: https://developer.apple.com/documentation/foundation/attributecontainer/builder
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeContainer.Builder

*Structure*

A type that iteratively builds attribute containers by setting attribute values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Builder<T> where T : AttributedStringKey
```

## Overview

The [`AttributeContainer.Builder`](builder.md) type lets you build [`AttributeContainer`](../attributecontainer.md) instances by chaining together several attributes in one expression. The following example shows this approach:

```swift
// An attribute container with the link and backgroundColor attributes.
let myContainer = AttributeContainer().link(myURL).backgroundColor(.yellow)
```

The first part of this expression, `AttributeContainer().link(URL(myURL))`, creates a builder to apply the [`link`](../attributescopes/foundationattributes/link.md) attribute to the empty [`AttributeContainer`](../attributecontainer.md). The builder’s [`callAsFunction(_:)`](builder/callasfunction(__)~36c3d1.md) returns a new [`AttributeContainer`](../attributecontainer.md) with this attribute set. Then the `backgroundColor(.yellow)` creates a second builder to modify the just-returned [`AttributeContainer`](../attributecontainer.md) by adding the [`backgroundColor`](../attributescopes/swiftuiattributes/backgroundcolor.md) attribute. The result is an [`AttributeContainer`](../attributecontainer.md) with both attributes set.

## Topics

### Calling Builder Functions

- [`callAsFunction(_:)`](builder/callasfunction(__)~36c3d1.md) — Builds an attribute container by setting an attribute and returning a modified attribute container.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Attributes

- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the attribute that corresponds to a specified key.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-657oj~9fb488.md) — Returns the attribute that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-3jcvx~0664b8.md) — Returns the attribute container that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-60ps5~4f5a4a.md) — Returns a modified attribute container as part of building a chain of attributes.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)-swift.type.subscript~344663.md) — Returns a modified attribute container as part of building a chain of attributes, for use as a static method.
- [`AttributedStringKey`](../attributedstringkey.md) — A type that defines an attribute’s name and type.
