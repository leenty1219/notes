---
title: "CMFormatDescription.Extensions"
path: /documentation/coremedia/cmformatdescription/extensions-swift.struct
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/extensions-swift.struct
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescription.Extensions

*Structure*

A type that describes format description extensions.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Extensions
```

## Topics

### Creating Extensions

- [`init()`](extensions-swift.struct/init().md) — Creates an empty `Extensions` structure.
- [`init(base:)`](extensions-swift.struct/init(base_)~adf9d4.md) — Creates an `Extensions` structure with existing values.

### Finding Extension Elements

- [`subscript(_:)`](extensions-swift.struct/subscript(__)-1c6vg~66638e.md)
- [`subscript(_:)`](extensions-swift.struct/subscript(__)-80zh8~715a1f.md)

### Constants

- [`CMFormatDescription.Extensions.Key`](extensions-swift.struct/key.md)
- [`CMFormatDescription.Extensions.Value`](extensions-swift.struct/value.md)

## Relationships

### Conforms To

- [`Collection`](../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Constants

- [`extensionKeysCommonWithImageBuffers`](extensionkeyscommonwithimagebuffers.md) — A constant that represents keys you use with video format description extensions and image buffers.
- [`typeID`](typeid.md) — A type identifier that corresponds to a description object.
- [`CMFormatDescription.MediaType`](mediatype-swift.struct.md) — A type that describes format description media.
- [`CMFormatDescription.MediaSubType`](mediasubtype-swift.struct.md) — A type that describes format description media subtypes.
- [`CMFormatDescription.TimeCode`](timecode.md) — A type that describes format description time codes.
- [`CMFormatDescription.EqualityMask`](equalitymask.md) — A type that describes format description equality masks.
- [`CMFormatDescription.ParameterSetCollection`](parametersetcollection.md) — Collection of parameter sets in a video format description.
