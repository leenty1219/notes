---
title: "kCGPDFXOutputIntentSubtype"
path: /documentation/coregraphics/kcgpdfxoutputintentsubtype
url: https://developer.apple.com/documentation/coregraphics/kcgpdfxoutputintentsubtype
kind: var
module: Core Graphics
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# kCGPDFXOutputIntentSubtype

*Global Variable*

The output intent subtype. This key is required.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
let kCGPDFXOutputIntentSubtype: CFString
```

## Discussion

The value of this key must be a [`CFString`](../corefoundation/cfstring.md) object equal to `"GTS_PDFX"`; otherwise, the dictionary is ignored.

## See Also

### Output Intent Keys

- [`kCGPDFXOutputConditionIdentifier`](kcgpdfxoutputconditionidentifier.md)
- [`kCGPDFXOutputCondition`](kcgpdfxoutputcondition.md) — A text string identifying the intended output device or production condition in a human-readable form.
- [`kCGPDFXRegistryName`](kcgpdfxregistryname.md)
- [`kCGPDFXInfo`](kcgpdfxinfo.md)
- [`kCGPDFXDestinationOutputProfile`](kcgpdfxdestinationoutputprofile.md)
