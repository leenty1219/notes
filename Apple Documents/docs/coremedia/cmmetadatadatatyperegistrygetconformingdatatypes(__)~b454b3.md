---
title: "CMMetadataDataTypeRegistryGetConformingDataTypes(_:)"
path: /documentation/coremedia/cmmetadatadatatyperegistrygetconformingdatatypes(_:)
url: https://developer.apple.com/documentation/coremedia/cmmetadatadatatyperegistrygetconformingdatatypes(_:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataDataTypeRegistryGetConformingDataTypes(_:)

*Function*

Returns the conforming data types for the data type, if any.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMetadataDataTypeRegistryGetConformingDataTypes(_ dataType: CFString) -> CFArray
```

## Parameters

- `dataType`: Identifier of the data type to be queried.

## Return Value

List of conforming data types registered for the given data type, or `NULL` if the data type has not been registered.

## See Also

### Inspecting Metadata

- [`CMMetadataDataTypeRegistryDataTypeIsRegistered(_:)`](cmmetadatadatatyperegistrydatatypeisregistered(__)~397eb7.md) — Returns a Boolean value that indicates the registration status of a data type identifier.
- [`CMMetadataDataTypeRegistryGetDataTypeDescription(_:)`](cmmetadatadatatyperegistrygetdatatypedescription(__)~9160e2.md) — Returns the data type description if it exists.
- [`CMMetadataDataTypeRegistryDataTypeConformsToDataType(_:conformsTo:)`](cmmetadatadatatyperegistrydatatypeconformstodatatype(__conformsto_)~aaec01.md) — Returns a Boolean value that indicates whether a data type conforms to another data type.
- [`CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_:)`](cmmetadatadatatyperegistrydatatypeisbasedatatype(__)~3dba0c.md) — Returns a Boolean value that indicates whether a data type identifier represents a base data type.
- [`CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_:)`](cmmetadatadatatyperegistrygetbasedatatypeforconformingdatatype(__)~63224d.md) — Returns the base data type identifier that a data type conforms to.
- [`CMMetadataDataTypeRegistryGetBaseDataTypes()`](cmmetadatadatatyperegistrygetbasedatatypes().md) — Returns an array of base data type identifiers.
