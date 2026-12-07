---
title: "kCGPDFXDestinationOutputProfile"
path: /documentation/coregraphics/kcgpdfxdestinationoutputprofile
url: https://developer.apple.com/documentation/coregraphics/kcgpdfxdestinationoutputprofile
kind: var
module: Core Graphics
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# kCGPDFXDestinationOutputProfile

*Global Variable*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
let kCGPDFXDestinationOutputProfile: CFString
```

## Discussion

An ICC profile stream defining the transformation from the PDF document’s source colors to output device colorants. This key is required if the value of [`kCGPDFXOutputConditionIdentifier`](kcgpdfxoutputconditionidentifier.md) does not specify a standard production condition. It is optional otherwise. If present, the value of this key must be an ICC-based color space specified as a `CGColorSpace` object.

## See Also

### Output Intent Keys

- [`kCGPDFXOutputIntentSubtype`](kcgpdfxoutputintentsubtype.md) — The output intent subtype. This key is required.
- [`kCGPDFXOutputConditionIdentifier`](kcgpdfxoutputconditionidentifier.md)
- [`kCGPDFXOutputCondition`](kcgpdfxoutputcondition.md) — A text string identifying the intended output device or production condition in a human-readable form.
- [`kCGPDFXRegistryName`](kcgpdfxregistryname.md)
- [`kCGPDFXInfo`](kcgpdfxinfo.md)
