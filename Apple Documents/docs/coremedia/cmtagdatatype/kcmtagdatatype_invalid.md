---
title: "kCMTagDataType_Invalid"
path: /documentation/coremedia/cmtagdatatype/kcmtagdatatype_invalid
url: https://developer.apple.com/documentation/coremedia/cmtagdatatype/kcmtagdatatype_invalid
kind: case
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# kCMTagDataType_Invalid

*Enumeration Case*

The tag value isn’t associated with any known data type.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
kCMTagDataType_Invalid
```

## Discussion

Avoid retrieving values from tags with this data type.

## See Also

### Tag Value Types

- [`kCMTagDataType_SInt64`](kcmtagdatatype_sint64.md) — The tag value is a signed 64-bit integer.
- [`kCMTagDataType_Float64`](kcmtagdatatype_float64.md) — The tag value is a 64-bit floating point number.
- [`kCMTagDataType_Flags`](kcmtagdatatype_flags.md) — The tag value is a 64-bit wide bitflag field.
- [`kCMTagDataType_OSType`](kcmtagdatatype_ostype.md) — The tag value is a 64-bit identifier used by the operating system.
