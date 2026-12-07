---
title: "CGPDFDictionaryGetArray(_:_:_:)"
path: /documentation/coregraphics/cgpdfdictionarygetarray(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfdictionarygetarray(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFDictionaryGetArray(_:_:_:)

*Function*

Returns whether there is a PDF array associated with a specified key in a PDF dictionary and, if so, retrieves that array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFDictionaryGetArray(_ dict: CGPDFDictionaryRef, _ key: UnsafePointer<CChar>, _ value: UnsafeMutablePointer<CGPDFArrayRef?>?) -> Bool
```

## Parameters

- `dict`: A PDF dictionary. If this parameter is not a valid PDF dictionary, the behavior is undefined.
- `key`: The key for the value to retrieve.
- `value`: On input, an uninitialized pointer to a PDF array. If the value associated with the specified key is a PDF array, then on return contains that array; otherwise the value is unspecified.

## Return Value

Returns [`true`](../swift/true.md) if there is a PDF array associated with the specified key; otherwise, [`false`](../swift/false.md).

## See Also

### Getting Data from a Dictionary

- [`CGPDFDictionaryGetBoolean(_:_:_:)`](cgpdfdictionarygetboolean(______)~cf90fc.md) — Returns whether there is a PDF Boolean value associated with a specified key in a PDF dictionary and, if so, retrieves the Boolean value.
- [`CGPDFDictionaryGetCount(_:)`](cgpdfdictionarygetcount(__)~6b4a16.md) — Returns the number of entries in a PDF dictionary.
- [`CGPDFDictionaryGetDictionary(_:_:_:)`](cgpdfdictionarygetdictionary(______)~80209d.md) — Returns whether there is another PDF dictionary associated with a specified key in a PDF dictionary and, if so, retrieves that dictionary.
- [`CGPDFDictionaryGetInteger(_:_:_:)`](cgpdfdictionarygetinteger(______)~0ed479.md) — Returns whether there is a PDF integer associated with a specified key in a PDF dictionary and, if so, retrieves that integer.
- [`CGPDFDictionaryGetName(_:_:_:)`](cgpdfdictionarygetname(______)~6cdcac.md) — Returns whether an object with a specified key in a PDF dictionary is a PDF name reference (represented as a constant C string) and, if so, retrieves that name.
- [`CGPDFDictionaryGetNumber(_:_:_:)`](cgpdfdictionarygetnumber(______)~3ba469.md) — Returns whether there is a PDF number associated with a specified key in a PDF dictionary and, if so, retrieves that number.
- [`CGPDFDictionaryGetObject(_:_:_:)`](cgpdfdictionarygetobject(______)~95d501.md) — Returns whether there is a PDF object associated with a specified key in a PDF dictionary and, if so, retrieves that object.
- [`CGPDFDictionaryGetStream(_:_:_:)`](cgpdfdictionarygetstream(______)~cef40f.md) — Returns whether there is a PDF stream associated with a specified key in a PDF dictionary and, if so, retrieves that stream.
- [`CGPDFDictionaryGetString(_:_:_:)`](cgpdfdictionarygetstring(______)~0ea1aa.md) — Returns whether there is a PDF string associated with a specified key in a PDF dictionary and, if so, retrieves that string.
