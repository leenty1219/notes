---
title: "CMMetadataDataTypeRegistryDataTypeIsRegistered(_:)"
path: /documentation/coremedia/cmmetadatadatatyperegistrydatatypeisregistered(_:)
url: https://developer.apple.com/documentation/coremedia/cmmetadatadatatyperegistrydatatypeisregistered(_:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataDataTypeRegistryDataTypeIsRegistered(_:)

*Function*

Returns a Boolean value that indicates the registration status of a data type identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMetadataDataTypeRegistryDataTypeIsRegistered(_ dataType: CFString) -> Bool
```

## Parameters

- `dataType`: Identifier of the data type to be checked.

## Return Value

[`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) if the data type has been registered; [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) otherwise.

## See Also

### Inspecting Metadata

- [`CMMetadataDataTypeRegistryGetDataTypeDescription(_:)`](cmmetadatadatatyperegistrygetdatatypedescription(__)~9160e2.md) — Returns the data type description if it exists.
- [`CMMetadataDataTypeRegistryGetConformingDataTypes(_:)`](cmmetadatadatatyperegistrygetconformingdatatypes(__)~b454b3.md) — Returns the conforming data types for the data type, if any.
- [`CMMetadataDataTypeRegistryDataTypeConformsToDataType(_:conformsTo:)`](cmmetadatadatatyperegistrydatatypeconformstodatatype(__conformsto_)~aaec01.md) — Returns a Boolean value that indicates whether a data type conforms to another data type.
- [`CMMetadataDataTypeRegistryDataTypeIsBaseDataType(_:)`](cmmetadatadatatyperegistrydatatypeisbasedatatype(__)~3dba0c.md) — Returns a Boolean value that indicates whether a data type identifier represents a base data type.
- [`CMMetadataDataTypeRegistryGetBaseDataTypeForConformingDataType(_:)`](cmmetadatadatatyperegistrygetbasedatatypeforconformingdatatype(__)~63224d.md) — Returns the base data type identifier that a data type conforms to.
- [`CMMetadataDataTypeRegistryGetBaseDataTypes()`](cmmetadatadatatyperegistrygetbasedatatypes().md) — Returns an array of base data type identifiers.
