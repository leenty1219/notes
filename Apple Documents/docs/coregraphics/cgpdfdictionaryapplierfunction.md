---
title: "CGPDFDictionaryApplierFunction"
path: /documentation/coregraphics/cgpdfdictionaryapplierfunction
url: https://developer.apple.com/documentation/coregraphics/cgpdfdictionaryapplierfunction
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPDFDictionaryApplierFunction

*Type Alias*

Performs custom processing on a key-value pair from a PDF dictionary, using optional contextual information.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGPDFDictionaryApplierFunction = (UnsafePointer<CChar>, CGPDFObjectRef, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `key`: The current key in the dictionary.
- `object`: The value in the dictionary associated with the key.
- `info`: The contextual information that your provided in the `info` parameter in [`CGPDFDictionaryApplyFunction(_:_:_:)`](cgpdfdictionaryapplyfunction(______)~01b03d.md).

## Discussion

[`CGPDFDictionaryApplierFunction`](cgpdfdictionaryapplierfunction.md) defines the callback for [`CGPDFDictionaryApplyFunction(_:_:_:)`](cgpdfdictionaryapplyfunction(______)~01b03d.md), that enumerates all of the entries in the dictionary, calling your custom applier function once for each entry. The current key, its associated value, and the contextual information are passed to your applier function using the `key`, `value`, and `info` parameters respectively.
