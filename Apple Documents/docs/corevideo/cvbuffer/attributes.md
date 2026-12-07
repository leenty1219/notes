---
title: "CVBuffer.Attributes"
path: /documentation/corevideo/cvbuffer/attributes
url: https://developer.apple.com/documentation/corevideo/cvbuffer/attributes
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVBuffer.Attributes

*Structure*

A partial set of pixel buffer creation attributes. This struct is useful for conveying partial requirements for pixel buffers to clients. This struct makes all properties of `CVPixelBuffer/CreationAttributes` optional.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@dynamicMemberLookup struct Attributes
```

## Topics

### Initializers

- [`init(_:)`](attributes/init(__)~00a2b9.md) — Convert CreationAttributes to Attributes *(deprecated)*
- [`init(merging:)`](attributes/init(merging_)~376492.md) — Resolve multiple attribute specifications into a single instance. *(deprecated)*
- [`init(pixelFormatTypes:size:compatibility:bytesPerRowAlignment:planeAlignment:extendedPixels:)`](attributes/init(pixelformattypes_size_compatibility_bytesperrowalignment_planealignment_extendedpixels_)~e609c1.md) *(deprecated)*
- [`init(rawAttributes:)`](attributes/init(rawattributes_)~0f8ce9.md) — Create an instance using a freeform attribute dictionary *(deprecated)*

### Instance Properties

- [`pixelFormatTypes`](attributes/pixelformattypes.md) — Allow multiple pixel formats to be specified in attributes *(deprecated)*
- [`rawAttributes`](attributes/rawattributes.md) *(deprecated)*

### Subscripts

- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-1c1om~bbaed9.md) *(deprecated)*
- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-1o2ji~167542.md) *(deprecated)*
- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-21rr~eb8533.md) *(deprecated)*
- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-3c1w8~e6bf92.md) *(deprecated)*
- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-5m9xn~66df94.md) *(deprecated)*
- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-6jvmi~f8562d.md) *(deprecated)*
- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-7bidb~6b2f9c.md) *(deprecated)*
- [`subscript(dynamicMember:)`](attributes/subscript(dynamicmember_)-9n8bh~24b2bd.md) *(deprecated)*

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
