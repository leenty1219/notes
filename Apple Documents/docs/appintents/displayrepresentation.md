---
title: "DisplayRepresentation"
path: /documentation/appintents/displayrepresentation
url: https://developer.apple.com/documentation/appintents/displayrepresentation
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# DisplayRepresentation

*Structure*

A type that describes the user interface presentation of a custom type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct DisplayRepresentation
```

## Mentioned in

- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Topics

### Creating a representation

- [`init(title:subtitle:image:)`](displayrepresentation/init(title_subtitle_image_)~363dd6.md)

### Displaying the content

- [`title`](displayrepresentation/title.md)
- [`subtitle`](displayrepresentation/subtitle.md)
- [`image`](displayrepresentation/image-swift.property.md)
- [`DisplayRepresentation.Image`](displayrepresentation/image-swift.struct.md)

### Initializers

- [`init(title:subtitle:image:synonyms:)`](displayrepresentation/init(title_subtitle_image_synonyms_)~9f656a.md)
- [`init(title:subtitle:synonyms:image:)`](displayrepresentation/init(title_subtitle_synonyms_image_)~d1ddcd.md) — Creates a display representation whose image is produced lazily by the given closure.

### Instance Properties

- [`synonyms`](displayrepresentation/synonyms.md) — A list of localized phrases that are synonyms of this particular display representation

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data representations

- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.
- [`TypeDisplayRepresentation`](typedisplayrepresentation.md) — A type that describes the user interface presentation of a custom type.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
