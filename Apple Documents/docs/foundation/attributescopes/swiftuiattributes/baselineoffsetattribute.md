---
title: "AttributeScopes.SwiftUIAttributes.BaselineOffsetAttribute"
path: /documentation/foundation/attributescopes/swiftuiattributes/baselineoffsetattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/swiftuiattributes/baselineoffsetattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.SwiftUIAttributes.BaselineOffsetAttribute

*Enumeration*

A key for the distance a run of attributed text shifts from its baseline.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum BaselineOffsetAttribute
```

## Overview

A positive value raises the run and a negative value lowers it, which lets you set a unit or a footnote marker above the surrounding text:

```
var measure = AttributedString("12 m")
if let unit = measure.range(of: "m") {
    measure[unit].baselineOffset = 6
}

Text(measure)
```

Shifting a run does not change the height of the line, so a large offset can push text into the line above or below.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
