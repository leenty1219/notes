---
title: "DisplayRepresentation.Image"
path: /documentation/appintents/displayrepresentation/image-swift.struct
url: https://developer.apple.com/documentation/appintents/displayrepresentation/image-swift.struct
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# DisplayRepresentation.Image

*Structure*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct Image
```

## Topics

### Structures

- [`DisplayRepresentation.Image.DisplayStyle`](image-swift.struct/displaystyle.md) — The style with which to display the image for this `DisplayRepresentation`.

### Initializers

- [`init(data:isTemplate:)`](image-swift.struct/init(data_istemplate_)~547d1f.md) — Creates an image object from the specified data.
- [`init(data:isTemplate:displayStyle:)`](image-swift.struct/init(data_istemplate_displaystyle_)~501c11.md) — Creates an image from the specified data, specifying the display style.
- [`init(named:isTemplate:)`](image-swift.struct/init(named_istemplate_)~d30654.md) — Creates an image object from an image file in the extension’s bundle.
- [`init(named:isTemplate:displayStyle:)`](image-swift.struct/init(named_istemplate_displaystyle_)~84acd5.md) — Creates an image from an image file in the extension’s bundle, specifying the display style.
- [`init(systemName:isTemplate:)`](image-swift.struct/init(systemname_istemplate_)~e75879.md) — Creates an image object that contains the specified system symbol image.
- [`init(systemName:tintColor:symbolConfiguration:)`](image-swift.struct/init(systemname_tintcolor_symbolconfiguration_)-3snvy~b2259d.md) — Creates an image object backed by the given SF Symbol name, with optional configuration options.
- [`init(systemName:tintColor:symbolConfiguration:)`](image-swift.struct/init(systemname_tintcolor_symbolconfiguration_)-5p911~671587.md) — Creates an image object backed by the given SF Symbol name, with optional configuration options.
- [`init(url:isTemplate:)`](image-swift.struct/init(url_istemplate_)~292c13.md) — Creates an image object from an image file in the local file system.
- [`init(url:isTemplate:displayStyle:)`](image-swift.struct/init(url_istemplate_displaystyle_)~c14b56.md) — Creates an image from an image file in the local file system, specifying the display style.
- [`init(url:width:height:isTemplate:)`](image-swift.struct/init(url_width_height_istemplate_)~a85cb0.md) — Creates an image object, of the specified size, from an image file in the local file system.
- [`init(url:width:height:isTemplate:displayStyle:)`](image-swift.struct/init(url_width_height_istemplate_displaystyle_)~6a7a82.md) — Creates an image, of the specified size, from an image file in the local file system, specifying the display style.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Displaying the content

- [`title`](title.md)
- [`subtitle`](subtitle.md)
- [`image`](image-swift.property.md)
