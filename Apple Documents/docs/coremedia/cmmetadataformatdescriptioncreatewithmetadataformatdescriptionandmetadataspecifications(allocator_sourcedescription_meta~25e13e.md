---
title: "CMMetadataFormatDescriptionCreateWithMetadataFormatDescriptionAndMetadataSpecifications(allocator:sourceDescription:metadataSpecifications:formatDescriptionOut:)"
path: /documentation/coremedia/cmmetadataformatdescriptioncreatewithmetadataformatdescriptionandmetadataspecifications(allocator:sourcedescription:metadataspecifications:formatdescriptionout:)
url: https://developer.apple.com/documentation/coremedia/cmmetadataformatdescriptioncreatewithmetadataformatdescriptionandmetadataspecifications(allocator:sourcedescription:metadataspecifications:formatdescriptionout:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataFormatDescriptionCreateWithMetadataFormatDescriptionAndMetadataSpecifications(allocator:sourceDescription:metadataSpecifications:formatDescriptionOut:)

*Function*

Creates a metadata format description by extending an existing description with the values you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMetadataFormatDescriptionCreateWithMetadataFormatDescriptionAndMetadataSpecifications(allocator: CFAllocator?, sourceDescription: CMMetadataFormatDescription, metadataSpecifications: CFArray, formatDescriptionOut: UnsafeMutablePointer<CMMetadataFormatDescription?>) -> OSStatus
```

## Parameters

- `allocator`: CFAllocator to be used. kCFAllocatorDefault if you don’t care.
- `sourceDescription`: Source metadata format description being extended
- `metadataSpecifications`: An array of dictionaries, each dictionary supplies a metadata identifier, a datatype, and an optional language tag.
- `formatDescriptionOut`: Returned newly created metadata CMFormatDescription

## See Also

### Working with Metadata Descriptions

- [`CMMetadataDescriptionFlavor`](cmmetadatadescriptionflavor.md) — Types that represent metadata format descriptions.
- [`CMMetadataFormatDescriptionCreateWithKeys(allocator:metadataType:keys:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithkeys(allocator_metadatatype_keys_formatdescriptionout_)~a006d9.md) — Creates a metadata format description with the metadata keys you specify.
- [`CMMetadataFormatDescriptionGetKeyWithLocalID(_:localKeyID:)`](cmmetadataformatdescriptiongetkeywithlocalid(__localkeyid_)~9f96fa.md) — Returns the key for the local identifier.
- [`CMMetadataFormatDescriptionCopyAsBigEndianMetadataDescriptionBlockBuffer(allocator:metadataFormatDescription:flavor:blockBufferOut:)`](cmmetadataformatdescriptioncopyasbigendianmetadatadescriptionblockbuffer(allocator_metadataformatdescription_flavor_bloc~c67cf3.md) — Copies the contents of a metadata format description to a buffer in big-endian byte order.
- [`CMMetadataFormatDescriptionCreateByMergingMetadataFormatDescriptions(allocator:sourceDescription:otherSourceDescription:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatebymergingmetadataformatdescriptions(allocator_sourcedescription_othersourcedescription_~b137a6.md) — Creates a metadata format description object by merging with another description.
- [`CMMetadataFormatDescriptionCreateFromBigEndianMetadataDescriptionBlockBuffer(allocator:bigEndianMetadataDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatefrombigendianmetadatadescriptionblockbuffer(allocator_bigendianmetadatadescriptionblock~efc5b6.md) — Creates a metadata format description from a big-endian metadata description structure inside a buffer.
- [`CMMetadataFormatDescriptionCreateFromBigEndianMetadataDescriptionData(allocator:bigEndianMetadataDescriptionData:size:flavor:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatefrombigendianmetadatadescriptiondata(allocator_bigendianmetadatadescriptiondata_size_fl~0ee291.md) — Creates a metadata format description from a big-endian metadata description structure.
- [`CMMetadataFormatDescriptionCreateWithMetadataSpecifications(allocator:metadataType:metadataSpecifications:formatDescriptionOut:)`](cmmetadataformatdescriptioncreatewithmetadataspecifications(allocator_metadatatype_metadataspecifications_formatdescript~13330e.md) — Creates a metadata format description with the specifications you specify.
- [`CMSwapBigEndianMetadataDescriptionToHost(_:_:)`](cmswapbigendianmetadatadescriptiontohost(____)~c64a3a.md) — Converts a metadata description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianMetadataDescriptionToBig(_:_:)`](cmswaphostendianmetadatadescriptiontobig(____)~0ea87e.md) — Converts a metadata description data structure from host-endian to big-endian, in place.
- [`CMMetadataFormatDescriptionGetIdentifiers(_:)`](cmmetadataformatdescriptiongetidentifiers(__)~337be7.md) — Returns an array of metadata identifiers from a metadata format description.
