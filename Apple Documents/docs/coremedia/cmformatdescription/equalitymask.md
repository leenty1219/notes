---
title: "CMFormatDescription.EqualityMask"
path: /documentation/coremedia/cmformatdescription/equalitymask
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/equalitymask
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescription.EqualityMask

*Structure*

A type that describes format description equality masks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct EqualityMask
```

## Topics

### Equality Masks

- [`all`](equalitymask/all.md)
- [`channelLayout`](equalitymask/channellayout.md)
- [`extensions`](equalitymask/extensions.md)
- [`magicCookie`](equalitymask/magiccookie.md)
- [`streamBasicDescription`](equalitymask/streambasicdescription.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`extensionKeysCommonWithImageBuffers`](extensionkeyscommonwithimagebuffers.md) — A constant that represents keys you use with video format description extensions and image buffers.
- [`typeID`](typeid.md) — A type identifier that corresponds to a description object.
- [`CMFormatDescription.MediaType`](mediatype-swift.struct.md) — A type that describes format description media.
- [`CMFormatDescription.MediaSubType`](mediasubtype-swift.struct.md) — A type that describes format description media subtypes.
- [`CMFormatDescription.TimeCode`](timecode.md) — A type that describes format description time codes.
- [`CMFormatDescription.Extensions`](extensions-swift.struct.md) — A type that describes format description extensions.
- [`CMFormatDescription.ParameterSetCollection`](parametersetcollection.md) — Collection of parameter sets in a video format description.
