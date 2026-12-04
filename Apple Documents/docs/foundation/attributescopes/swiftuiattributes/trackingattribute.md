---
title: "AttributeScopes.SwiftUIAttributes.TrackingAttribute"
path: /documentation/foundation/attributescopes/swiftuiattributes/trackingattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/swiftuiattributes/trackingattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.SwiftUIAttributes.TrackingAttribute

*Enumeration*

A key for the space added between every character of a run of attributed text.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum TrackingAttribute
```

## Overview

Tracking spreads a run out evenly, which suits a short label set in capitals. Give a positive value to open the run up and a negative value to tighten it:

```
var label = AttributedString("SOLD OUT")
label.tracking = 3

Text(label)
```

To adjust only the gap between particular pairs of letters, use [`AttributeScopes.SwiftUIAttributes.KerningAttribute`](kerningattribute.md).

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
