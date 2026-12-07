---
title: "CMMetadataDataTypeRegistryDataTypeConformsToDataType(_:conformsTo:)"
path: /documentation/coremedia/cmmetadatadatatyperegistrydatatypeconformstodatatype(_:conformsto:)
url: https://developer.apple.com/documentation/coremedia/cmmetadatadatatyperegistrydatatypeconformstodatatype(_:conformsto:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataDataTypeRegistryDataTypeConformsToDataType(_:conformsTo:)

*Function*

Returns a Boolean value that indicates whether a data type conforms to another data type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMetadataDataTypeRegistryDataTypeConformsToDataType(_ dataType: CFString, conformsTo conformsToDataType: CFString) -> Bool
```

## Parameters

- `dataType`: Identifier of the data type to be tested.
- `conformsToDataType`: Identifier of the data type against which to test for conformance.

## Return Value

[`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) if first data type conforms to the second data type; [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) otherwise.

## Discussion

A given data type will conform to a second data type if any of the following are true:

1. The data type identifiers are the same.
2. The first data type identifier’s conformance list contains the second data type identifier.
3. A recursive search of the conforming data types for each element in the first data type’s conformance list yields the second data type identifier.

## See Also

### Inspecting Metadata

- [`CMMetadataDataTypeRegistryDataTypeIsRegistered(_:)`](cmmetadatadatatyperegistrydatatypeisregistered(__)~397eb7.md) — Returns a Boolean value that indicates the registration status of a data type identifier.
- [`CMMetadataDataTypeRegistryGetDataTypeDescription(_:)`](cmmetadatadatatyperegistrygetdatatypedescription(__)~9160e2.md) — Returns the data type description if it exists.
- [`CMMetadataDataTypeRegistryGetConformingDataTypes(_:)`](cmmetadatadatatyperegistrygetconformingdatatypes(__)~b454b3.md) — Returns the conforming data types for the data type, if any.
- [`CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_:)`](cmmetadatadatatyperegistrydatatypeisbasedatatype(__)~3dba0c.md) — Returns a Boolean value that indicates whether a data type identifier represents a base data type.
- [`CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_:)`](cmmetadatadatatyperegistrygetbasedatatypeforconformingdatatype(__)~63224d.md) — Returns the base data type identifier that a data type conforms to.
- [`CMMetadataDataTypeRegistryGetBaseDataTypes()`](cmmetadatadatatyperegistrygetbasedatatypes().md) — Returns an array of base data type identifiers.
