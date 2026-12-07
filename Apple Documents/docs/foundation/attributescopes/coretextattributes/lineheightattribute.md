---
title: "AttributeScopes.CoreTextAttributes.LineHeightAttribute"
path: /documentation/foundation/attributescopes/coretextattributes/lineheightattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/coretextattributes/lineheightattribute
kind: enum
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributeScopes.CoreTextAttributes.LineHeightAttribute

*Enumeration*

An attribute for defining the height of lines in a text.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@frozen enum LineHeightAttribute
```

## Overview

> **Important**
>
> Note that this attribute is not for usage with CoreText APIs directly, but exposed to give other frameworks common vocabulary to express the line height concept as defined by CoreText in Swift. For more details, see [`AttributeScopes.CoreTextAttributes`](../coretextattributes.md).

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
