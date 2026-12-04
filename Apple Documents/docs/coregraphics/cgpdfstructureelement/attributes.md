---
title: "CGPDFStructureElement.Attributes"
path: /documentation/coregraphics/cgpdfstructureelement/attributes
url: https://developer.apple.com/documentation/coregraphics/cgpdfstructureelement/attributes
kind: struct
module: Core Graphics
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# CGPDFStructureElement.Attributes

*Structure*

The accessibility and presentation attributes of a structure element.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Attributes
```

## Overview

The underlying tagged-PDF API accepts these attributes only at creation time, so they are supplied as a value when constructing a `CGPDFStructureElement` rather than mutated afterwards.

## Topics

### Initializers

- [`init(title:language:alternativeText:expansionText:actualText:)`](attributes/init(title_language_alternativetext_expansiontext_actualtext_)~79f59f.md)

### Instance Properties

- [`actualText`](attributes/actualtext.md) — Text that is an exact replacement for the element and its children, used when extracting the document’s contents.
- [`alternativeText`](attributes/alternativetext.md) — An alternate description of the element and its children, typically used for graphical content such as an image.
- [`expansionText`](attributes/expansiontext.md) — The expansion of an abbreviation or acronym.
- [`language`](attributes/language.md) — The natural language of the element’s content, used when it differs from the document’s language.
- [`title`](attributes/title.md) — A human-readable title for the element. Presentational only; it should not be relied upon for accessibility.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
