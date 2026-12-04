---
title: "MLFeatureValue.ImageOption"
path: /documentation/coreml/mlfeaturevalue/imageoption
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/imageoption
kind: struct
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLFeatureValue.ImageOption

*Structure*

The initializer options you use to crop and scale an image when creating an image feature value.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct ImageOption
```

## Topics

### Image options keys

- [`cropRect`](imageoption/croprect.md) — The option you use to crop an image when creating an image feature value.
- [`cropAndScale`](imageoption/cropandscale.md) — The option you use to crop and scale an image when creating an image feature value.

### Image option key initializers

- [`init(_:)`](imageoption/init(__)~00a2b9.md) — Creates an image feature option key from a string.
- [`init(rawValue:)`](imageoption/init(rawvalue_)~856649.md) — Creates an image feature option key from a raw value string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating image feature values

- [`init(pixelBuffer:)`](init(pixelbuffer_)~baad67.md) — Creates a feature value that contains an image from a pixel buffer.
- [`init(CGImage:pixelsWide:pixelsHigh:pixelFormatType:options:)`](init(cgimage_pixelswide_pixelshigh_pixelformattype_options_)-2zg43~1e1c4a.md) — Creates a feature value that contains an image defined by a core graphics image and its size and pixel format.
- [`init(CGImage:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](init(cgimage_orientation_pixelswide_pixelshigh_pixelformattype_options_)-4nme0~cb7e97.md) — Creates a feature value that contains an image defined by a core graphics image and its orientation, size, and pixel format.
- [`init(CGImage:constraint:options:)`](init(cgimage_constraint_options_)-1j00l~b616fd.md) — Creates a feature value that contains an image defined by a core graphics image and a constraint.
- [`init(CGImage:orientation:constraint:options:)`](init(cgimage_orientation_constraint_options_)-87vk0~b992a3.md) — Creates a feature value that contains an image defined by a core graphics image, an orientation, and a constraint.
- [`init(imageAtURL:pixelsWide:pixelsHigh:pixelFormatType:options:)`](init(imageaturl_pixelswide_pixelshigh_pixelformattype_options_)~c10a7d.md) — Creates a feature value that contains an image defined by an image URL and the image’s size and pixel format.
- [`init(imageAtURL:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](init(imageaturl_orientation_pixelswide_pixelshigh_pixelformattype_options_)~70d478.md) — Creates a feature value that contains an image defined by an image URL and the image’s orientation, size, and pixel format.
- [`init(imageAtURL:constraint:options:)`](init(imageaturl_constraint_options_)~3924ed.md) — Creates a feature value that contains an image defined by an image URL and a constraint.
- [`init(imageAtURL:orientation:constraint:options:)`](init(imageaturl_orientation_constraint_options_)~078300.md) — Creates a feature value that contains an image defined by an image URL, an orientation, and a constraint.
- [`MLImageConstraint`](../mlimageconstraint.md) — The width, height, and pixel format constraints of an image feature.
