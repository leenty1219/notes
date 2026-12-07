---
title: "init(fromVersionString:)"
path: /documentation/healthkit/hkfhirversion/init(fromversionstring:)
url: https://developer.apple.com/documentation/healthkit/hkfhirversion/init(fromversionstring:)
kind: init
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+"
---

# init(fromVersionString:)

*Initializer*

Creates an FHIR version object from a string representation of the version.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+

```swift
convenience init(fromVersionString versionString: String) throws
```

## Parameters

- `versionString`: A string representing the version.

## Discussion

The string must be in the following format: `<major>.<minor>.<patch>`.

## See Also

### Creating Version Objects

- [`primaryDSTU2()`](primarydstu2().md) — Returns the primary Second Draft Standard for Trial Use (DSTU2) version.
- [`primaryR4()`](primaryr4().md) — Returns the primary Release 4 (R4) version.
