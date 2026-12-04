---
title: "CMClosedCaptionDescriptionFlavor"
path: /documentation/coremedia/cmclosedcaptiondescriptionflavor
url: https://developer.apple.com/documentation/coremedia/cmclosedcaptiondescriptionflavor
kind: struct
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClosedCaptionDescriptionFlavor

*Structure*

Types that represent closed caption format descriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMClosedCaptionDescriptionFlavor
```

## Topics

### Initializers

- [`init(_:)`](cmclosedcaptiondescriptionflavor/init(__)~00a2b9.md) — Creates a closed caption description flavor.
- [`init(rawValue:)`](cmclosedcaptiondescriptionflavor/init(rawvalue_)~856649.md) — Creates a closed caption description flavor.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with Closed Captioning Descriptions

- [`CMClosedCaptionFormatDescriptionCopyAsBigEndianClosedCaptionDescriptionBlockBuffer(allocator:closedCaptionFormatDescription:flavor:blockBufferOut:)`](cmclosedcaptionformatdescriptioncopyasbigendianclosedcaptiondescriptionblockbuffer(allocator_closedcaptionformatdescript~119321.md) — Copies the contents of a closed caption format description to a buffer in big-endian byte order.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionBlockBuffer(allocator:bigEndianClosedCaptionDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptionblockbuffer(allocator_bigendianclosedcaptiond~51e2ed.md) — Creates a closed caption format description from a big-endian closed caption description structure in a buffer.
- [`CMClosedCaptionFormatDescriptionCreateFromBigEndianClosedCaptionDescriptionData(allocator:bigEndianClosedCaptionDescriptionData:size:flavor:formatDescriptionOut:)`](cmclosedcaptionformatdescriptioncreatefrombigendianclosedcaptiondescriptiondata(allocator_bigendianclosedcaptiondescript~c4e9aa.md) — Creates a closed caption format description from a big-endian closed caption description structure.
- [`CMSwapHostEndianClosedCaptionDescriptionToBig(_:_:)`](cmswaphostendianclosedcaptiondescriptiontobig(____)~e63d43.md) — Converts a closed caption description structure from host-endian to big-endian, in place.
- [`CMSwapBigEndianClosedCaptionDescriptionToHost(_:_:)`](cmswapbigendianclosedcaptiondescriptiontohost(____)~4bafa7.md) — Converts a closed caption description structure from big-endian to host-endian, in place.
