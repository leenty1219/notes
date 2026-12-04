---
title: "AttributeScopes.SwiftUIAttributes.StrikethroughStyleAttribute"
path: /documentation/foundation/attributescopes/swiftuiattributes/strikethroughstyleattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/swiftuiattributes/strikethroughstyleattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.SwiftUIAttributes.StrikethroughStyleAttribute

*Enumeration*

A key for the line drawn through a run of attributed text.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum StrikethroughStyleAttribute
```

## Overview

Set this key to mark text as no longer current, such as a completed item or a superseded price. The value carries both the pattern and the color of the line:

```
var price = AttributedString("$24.00")
price.strikethroughStyle = .single

Text(price)
```

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
