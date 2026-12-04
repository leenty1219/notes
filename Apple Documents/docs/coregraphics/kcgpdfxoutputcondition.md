---
title: "kCGPDFXOutputCondition"
path: /documentation/coregraphics/kcgpdfxoutputcondition
url: https://developer.apple.com/documentation/coregraphics/kcgpdfxoutputcondition
kind: var
module: Core Graphics
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# kCGPDFXOutputCondition

*Global Variable*

A text string identifying the intended output device or production condition in a human-readable form.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
let kCGPDFXOutputCondition: CFString
```

## Discussion

This key is optional. If present, the value of this key must be a [`CFString`](../corefoundation/cfstring.md) object.

## See Also

### Output Intent Keys

- [`kCGPDFXOutputIntentSubtype`](kcgpdfxoutputintentsubtype.md) — The output intent subtype. This key is required.
- [`kCGPDFXOutputConditionIdentifier`](kcgpdfxoutputconditionidentifier.md)
- [`kCGPDFXRegistryName`](kcgpdfxregistryname.md)
- [`kCGPDFXInfo`](kcgpdfxinfo.md)
- [`kCGPDFXDestinationOutputProfile`](kcgpdfxdestinationoutputprofile.md)
