---
title: "AttributeScopes.SwiftUIAttributes.KerningAttribute"
path: /documentation/foundation/attributescopes/swiftuiattributes/kerningattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/swiftuiattributes/kerningattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.SwiftUIAttributes.KerningAttribute

*Enumeration*

A key for the space added between specific pairs of characters in a run of attributed text.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum KerningAttribute
```

## Overview

Kerning adjusts the gap between individual pairs, such as the two letters in “AV”, so that the pair looks evenly spaced. Give a positive value to open the pairs up and a negative value to tighten them:

```
var title = AttributedString("AVIATION")
title.kern = 2

Text(title)
```

To space every character of a run apart by the same amount instead, use [`AttributeScopes.SwiftUIAttributes.TrackingAttribute`](trackingattribute.md).

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
