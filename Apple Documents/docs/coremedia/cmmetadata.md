---
title: "CMMetadata"
path: /documentation/coremedia/cmmetadata
url: https://developer.apple.com/documentation/coremedia/cmmetadata
kind: collectionGroup
module: Core Media
---

# CMMetadata

*API Collection*

The APIs for working with the framework’s Metadata Identifier Services and Metadata Data Type Registry.

## Overview

The Core Media framework provides two services: Metadata Identifier Services and the Metadata Data Type Registry.

Metadata Identifier Services provide a means of encoding the metadata identifying tuple (four-byte key namespace and N-byte key value) into [`CFString`](../corefoundation/cfstring.md), and back again.

The Metadata Data Type Registry allows a process to register metadata data types that conform to a base data type and (optionally) other registered data types. The registry simplifies the process of creating format descriptions for nontrivial metadata values and allowing clients to indicate how to interpret metadata.

## Topics

### Creating Metadata Identifiers

- [`CMMetadataCreateIdentifierForKeyAndKeySpace(allocator:key:keySpace:identifierOut:)`](cmmetadatacreateidentifierforkeyandkeyspace(allocator_key_keyspace_identifierout_)~cef833.md) — Creates a URL-like string identifier that represents a key or keyspace tuple.
- [`CMMetadataCreateKeyFromIdentifier(allocator:identifier:keyOut:)`](cmmetadatacreatekeyfromidentifier(allocator_identifier_keyout_)~ce4ca9.md) — Creates a copy of the key by using an identifier.
- [`CMMetadataCreateKeyFromIdentifierAsCFData(allocator:identifier:keyOut:)`](cmmetadatacreatekeyfromidentifierascfdata(allocator_identifier_keyout_)~9808b6.md) — Creates a copy of the key by using an identifier, and results in a core foundation data object.
- [`CMMetadataCreateKeySpaceFromIdentifier(allocator:identifier:keySpaceOut:)`](cmmetadatacreatekeyspacefromidentifier(allocator_identifier_keyspaceout_)~4471f3.md) — Creates a copy of the keyspace by using an identifier.

### Registering Metadata

- [`CMMetadataDataTypeRegistryRegisterDataType(_:description:conformingDataTypes:)`](cmmetadatadatatyperegistryregisterdatatype(__description_conformingdatatypes_)~83ef9f.md) — Register a data type with the data type registry.

### Inspecting Metadata

- [`CMMetadataDataTypeRegistryDataTypeIsRegistered(_:)`](cmmetadatadatatyperegistrydatatypeisregistered(__)~397eb7.md) — Returns a Boolean value that indicates the registration status of a data type identifier.
- [`CMMetadataDataTypeRegistryGetDataTypeDescription(_:)`](cmmetadatadatatyperegistrygetdatatypedescription(__)~9160e2.md) — Returns the data type description if it exists.
- [`CMMetadataDataTypeRegistryGetConformingDataTypes(_:)`](cmmetadatadatatyperegistrygetconformingdatatypes(__)~b454b3.md) — Returns the conforming data types for the data type, if any.
- [`CMMetadataDataTypeRegistryDataTypeConformsToDataType(_:conformsTo:)`](cmmetadatadatatyperegistrydatatypeconformstodatatype(__conformsto_)~aaec01.md) — Returns a Boolean value that indicates whether a data type conforms to another data type.
- [`CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_:)`](cmmetadatadatatyperegistrydatatypeisbasedatatype(__)~3dba0c.md) — Returns a Boolean value that indicates whether a data type identifier represents a base data type.
- [`CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_:)`](cmmetadatadatatyperegistrygetbasedatatypeforconformingdatatype(__)~63224d.md) — Returns the base data type identifier that a data type conforms to.
- [`CMMetadataDataTypeRegistryGetBaseDataTypes()`](cmmetadatadatatyperegistrygetbasedatatypes().md) — Returns an array of base data type identifiers.

### Constants

- [Metadata Identifier Error Codes](metadata-identifier-errors.md) — Error codes that indicate metadata identifier errors.
- [Metadata Registry Error Codes](metadata-registry-errors.md) — Error codes that indicate metadata registry errors.
- [Metadata Identifier Keyspaces](metadata-identifier-keyspaces.md) — Constants that describe metadata identifier keyspaces.
- [Metadata Identifiers](metadata-identifiers.md) — Constants that describe metadata identifiers.
- [Metadata Base Data Types](metadata-base-data-types.md) — Constants that describe metadata base data types.
- [Metadata Data Types](metadata-data-types.md) — Constants that describe metadata data types.

## See Also

### Metadata

- [CMTag](cmtag-api.md) — Types and interfaces for working with Core Media tags.
- [`CMTag`](cmtag-swift.class.md) — A tag to set additional metadata on media buffers.
- [`CMTypedTag`](cmtypedtag.md) — A tag to set additional metadata on media buffers, with an associated Swift type for its value.
- [CMTagCollection](cmtagcollection.md) — Objective-C types and interfaces for working with Core Media tag collections.
- [`CMProjectionType`](cmprojectiontype.md) — Constants describing the projection surface information in a 3D video buffer or channel.
- [`CMStereoViewComponents`](cmstereoviewcomponents.md) — Constants describing the stereo views contained within a buffer or channel.
- [`CMStereoViewInterpretationOptions`](cmstereoviewinterpretationoptions.md) — Create a set of stereo view interpretation options from a constant.
- [`CMPackingType`](cmpackingtype.md) — The type of packing within each video frame, if any.
