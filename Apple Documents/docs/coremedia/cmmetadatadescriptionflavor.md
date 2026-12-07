---
title: "CMMetadataDescriptionFlavor"
path: /documentation/coremedia/cmmetadatadescriptionflavor
url: https://developer.apple.com/documentation/coremedia/cmmetadatadescriptionflavor
kind: struct
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataDescriptionFlavor

*Structure*

Types that represent metadata format descriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMMetadataDescriptionFlavor
```

## Topics

### Creating Metadata Description Flavors

- [`init(_:)`](cmmetadatadescriptionflavor/init(__)~00a2b9.md) — Creates a metadata description flavor.
- [`init(rawValue:)`](cmmetadatadescriptionflavor/init(rawvalue_)~856649.md) — Creates a metadata description flavor.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with Metadata Descriptions

- [`CMMetadataFormatDescriptionCreateWithKeys(allocator:metadataType:keys:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithkeys(allocator_metadatatype_keys_formatdescriptionout_)~a006d9.md) — Creates a metadata format description with the metadata keys you specify.
- [`CMMetadataFormatDescriptionGetKeyWithLocalID(_:localKeyID:)`](cmmetadataformatdescriptiongetkeywithlocalid(__localkeyid_)~9f96fa.md) — Returns the key for the local identifier.
- [`CMMetadataFormatDescriptionCopyAsBigEndianMetadataDescriptionBlockBuffer(allocator:metadataFormatDescription:flavor:blockBufferOut:)`](cmmetadataformatdescriptioncopyasbigendianmetadatadescriptionblockbuffer(allocator_metadataformatdescription_flavor_bloc~c67cf3.md) — Copies the contents of a metadata format description to a buffer in big-endian byte order.
- [`CMMetadataFormatDescriptionCreateByMergingMetadataFormatDescriptions(allocator:sourceDescription:otherSourceDescription:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatebymergingmetadataformatdescriptions(allocator_sourcedescription_othersourcedescription_~b137a6.md) — Creates a metadata format description object by merging with another description.
- [`CMMetadataFormatDescriptionCreateFromBigEndianMetadataDescriptionBlockBuffer(allocator:bigEndianMetadataDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatefrombigendianmetadatadescriptionblockbuffer(allocator_bigendianmetadatadescriptionblock~efc5b6.md) — Creates a metadata format description from a big-endian metadata description structure inside a buffer.
- [`CMMetadataFormatDescriptionCreateFromBigEndianMetadataDescriptionData(allocator:bigEndianMetadataDescriptionData:size:flavor:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatefrombigendianmetadatadescriptiondata(allocator_bigendianmetadatadescriptiondata_size_fl~0ee291.md) — Creates a metadata format description from a big-endian metadata description structure.
- [`CMMetadataFormatDescriptionCreateWithMetadataFormatDescriptionAndMetadataSpecifications(allocator:sourceDescription:metadataSpecifications:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithmetadataformatdescriptionandmetadataspecifications(allocator_sourcedescription_meta~25e13e.md) — Creates a metadata format description by extending an existing description with the values you specify.
- [`CMMetadataFormatDescriptionCreateWithMetadataSpecifications(allocator:metadataType:metadataSpecifications:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithmetadataspecifications(allocator_metadatatype_metadataspecifications_formatdescript~13330e.md) — Creates a metadata format description with the specifications you specify.
- [`CMSwapBigEndianMetadataDescriptionToHost(_:_:)`](cmswapbigendianmetadatadescriptiontohost(____)~c64a3a.md) — Converts a metadata description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianMetadataDescriptionToBig(_:_:)`](cmswaphostendianmetadatadescriptiontobig(____)~0ea87e.md) — Converts a metadata description data structure from host-endian to big-endian, in place.
- [`CMMetadataFormatDescriptionGetIdentifiers(_:)`](cmmetadataformatdescriptiongetidentifiers(__)~337be7.md) — Returns an array of metadata identifiers from a metadata format description.
