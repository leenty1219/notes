---
title: "CGPDFDictionaryGetCount(_:)"
path: /documentation/coregraphics/cgpdfdictionarygetcount(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfdictionarygetcount(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFDictionaryGetCount(_:)

*Function*

Returns the number of entries in a PDF dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFDictionaryGetCount(_ dict: CGPDFDictionaryRef) -> Int
```

## Parameters

- `dict`: A PDF dictionary. If this parameter is not a valid PDF dictionary, the behavior is undefined.

## Return Value

Returns the number of entries in the dictionary.

## See Also

### Getting Data from a Dictionary

- [`CGPDFDictionaryGetArray(_:_:_:)`](cgpdfdictionarygetarray(______)~a3c763.md) — Returns whether there is a PDF array associated with a specified key in a PDF dictionary and, if so, retrieves that array.
- [`CGPDFDictionaryGetBoolean(_:_:_:)`](cgpdfdictionarygetboolean(______)~cf90fc.md) — Returns whether there is a PDF Boolean value associated with a specified key in a PDF dictionary and, if so, retrieves the Boolean value.
- [`CGPDFDictionaryGetDictionary(_:_:_:)`](cgpdfdictionarygetdictionary(______)~80209d.md) — Returns whether there is another PDF dictionary associated with a specified key in a PDF dictionary and, if so, retrieves that dictionary.
- [`CGPDFDictionaryGetInteger(_:_:_:)`](cgpdfdictionarygetinteger(______)~0ed479.md) — Returns whether there is a PDF integer associated with a specified key in a PDF dictionary and, if so, retrieves that integer.
- [`CGPDFDictionaryGetName(_:_:_:)`](cgpdfdictionarygetname(______)~6cdcac.md) — Returns whether an object with a specified key in a PDF dictionary is a PDF name reference (represented as a constant C string) and, if so, retrieves that name.
- [`CGPDFDictionaryGetNumber(_:_:_:)`](cgpdfdictionarygetnumber(______)~3ba469.md) — Returns whether there is a PDF number associated with a specified key in a PDF dictionary and, if so, retrieves that number.
- [`CGPDFDictionaryGetObject(_:_:_:)`](cgpdfdictionarygetobject(______)~95d501.md) — Returns whether there is a PDF object associated with a specified key in a PDF dictionary and, if so, retrieves that object.
- [`CGPDFDictionaryGetStream(_:_:_:)`](cgpdfdictionarygetstream(______)~cef40f.md) — Returns whether there is a PDF stream associated with a specified key in a PDF dictionary and, if so, retrieves that stream.
- [`CGPDFDictionaryGetString(_:_:_:)`](cgpdfdictionarygetstring(______)~0ea1aa.md) — Returns whether there is a PDF string associated with a specified key in a PDF dictionary and, if so, retrieves that string.
