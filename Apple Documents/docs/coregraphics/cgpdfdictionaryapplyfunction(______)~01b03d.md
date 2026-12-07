---
title: "CGPDFDictionaryApplyFunction(_:_:_:)"
path: /documentation/coregraphics/cgpdfdictionaryapplyfunction(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfdictionaryapplyfunction(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFDictionaryApplyFunction(_:_:_:)

*Function*

Applies a function to each entry in a dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFDictionaryApplyFunction(_ dict: CGPDFDictionaryRef, _ function: CGPDFDictionaryApplierFunction, _ info: UnsafeMutableRawPointer?)
```

## Parameters

- `dict`: A PDF dictionary. If this parameter is not a valid PDF dictionary, the behavior is undefined.
- `function`: The function to apply to each entry in the dictionary.
- `info`: A pointer to contextual information to pass to the function.

## Discussion

This function enumerates all of the entries in the dictionary, calling the function once for each. The current key, its associated value, and the contextual information are passed to the function (see also [`CGPDFDictionaryApplierFunction`](cgpdfdictionaryapplierfunction.md)).
