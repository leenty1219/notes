---
title: "CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_:)"
path: /documentation/coremedia/cmmetadatadatatyperegistrygetbasedatatypeforconformingdatatype(_:)
url: https://developer.apple.com/documentation/coremedia/cmmetadatadatatyperegistrygetbasedatatypeforconformingdatatype(_:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_:)

*Function*

Returns the base data type identifier that a data type conforms to.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_ dataType: CFString) -> CFString
```

## Parameters

- `dataType`: Identifier of the data type to be queried.

## Return Value

Identifier of the base data type to which the given data type conforms.

## Discussion

There are a set of base data types that seed the data type registry. All valid data types will have their conformance search end with a base data type.

## See Also

### Inspecting Metadata

- [`CMMetadataDataTypeRegistryDataTypeIsRegistered(_:)`](cmmetadatadatatyperegistrydatatypeisregistered(__)~397eb7.md) — Returns a Boolean value that indicates the registration status of a data type identifier.
- [`CMMetadataDataTypeRegistryGetDataTypeDescription(_:)`](cmmetadatadatatyperegistrygetdatatypedescription(__)~9160e2.md) — Returns the data type description if it exists.
- [`CMMetadataDataTypeRegistryGetConformingDataTypes(_:)`](cmmetadatadatatyperegistrygetconformingdatatypes(__)~b454b3.md) — Returns the conforming data types for the data type, if any.
- [`CMMetadataDataTypeRegistryDataTypeConformsToDataType(_:conformsTo:)`](cmmetadatadatatyperegistrydatatypeconformstodatatype(__conformsto_)~aaec01.md) — Returns a Boolean value that indicates whether a data type conforms to another data type.
- [`CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_:)`](cmmetadatadatatyperegistrydatatypeisbasedatatype(__)~3dba0c.md) — Returns a Boolean value that indicates whether a data type identifier represents a base data type.
- [`CMMetadataDataTypeRegistryGetBaseDataTypes()`](cmmetadatadatatyperegistrygetbasedatatypes().md) — Returns an array of base data type identifiers.
