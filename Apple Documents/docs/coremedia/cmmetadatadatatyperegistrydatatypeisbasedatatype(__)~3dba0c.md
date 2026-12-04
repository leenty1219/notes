---
title: "CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_:)"
path: /documentation/coremedia/cmmetadatadatatyperegistrydatatypeisbasedatatype(_:)
url: https://developer.apple.com/documentation/coremedia/cmmetadatadatatyperegistrydatatypeisbasedatatype(_:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_:)

*Function*

Returns a Boolean value that indicates whether a data type identifier represents a base data type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_ dataType: CFString) -> Bool
```

## Parameters

- `dataType`: Identifier of the data type to be queried.

## Return Value

[`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) if first data type conforms to the second data type; [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) otherwise.

## Discussion

This is simply a convenience method to test to see if a given data type identifier is in the array returned by [`CMMetadataDataTypeRegistryGetBaseDataTypes()`](cmmetadatadatatyperegistrygetbasedatatypes().md).

## See Also

### Inspecting Metadata

- [`CMMetadataDataTypeRegistryDataTypeIsRegistered(_:)`](cmmetadatadatatyperegistrydatatypeisregistered(__)~397eb7.md) — Returns a Boolean value that indicates the registration status of a data type identifier.
- [`CMMetadataDataTypeRegistryGetDataTypeDescription(_:)`](cmmetadatadatatyperegistrygetdatatypedescription(__)~9160e2.md) — Returns the data type description if it exists.
- [`CMMetadataDataTypeRegistryGetConformingDataTypes(_:)`](cmmetadatadatatyperegistrygetconformingdatatypes(__)~b454b3.md) — Returns the conforming data types for the data type, if any.
- [`CMMetadataDataTypeRegistryDataTypeConformsToDataType(_:conformsTo:)`](cmmetadatadatatyperegistrydatatypeconformstodatatype(__conformsto_)~aaec01.md) — Returns a Boolean value that indicates whether a data type conforms to another data type.
- [`CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_:)`](cmmetadatadatatyperegistrygetbasedatatypeforconformingdatatype(__)~63224d.md) — Returns the base data type identifier that a data type conforms to.
- [`CMMetadataDataTypeRegistryGetBaseDataTypes()`](cmmetadatadatatyperegistrygetbasedatatypes().md) — Returns an array of base data type identifiers.
