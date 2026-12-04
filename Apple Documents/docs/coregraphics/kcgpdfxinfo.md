---
title: "kCGPDFXInfo"
path: /documentation/coregraphics/kcgpdfxinfo
url: https://developer.apple.com/documentation/coregraphics/kcgpdfxinfo
kind: var
module: Core Graphics
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# kCGPDFXInfo

*Global Variable*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.4+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
let kCGPDFXInfo: CFString
```

## Discussion

A human-readable text string containing additional information or comments about the intended target device or production condition. This key is required if the value of [`kCGPDFXOutputConditionIdentifier`](kcgpdfxoutputconditionidentifier.md) does not specify a standard production condition. It is optional otherwise. If present, the value of this key must be a [`CFString`](../corefoundation/cfstring.md) object.

## See Also

### Output Intent Keys

- [`kCGPDFXOutputIntentSubtype`](kcgpdfxoutputintentsubtype.md) — The output intent subtype. This key is required.
- [`kCGPDFXOutputConditionIdentifier`](kcgpdfxoutputconditionidentifier.md)
- [`kCGPDFXOutputCondition`](kcgpdfxoutputcondition.md) — A text string identifying the intended output device or production condition in a human-readable form.
- [`kCGPDFXRegistryName`](kcgpdfxregistryname.md)
- [`kCGPDFXDestinationOutputProfile`](kcgpdfxdestinationoutputprofile.md)
